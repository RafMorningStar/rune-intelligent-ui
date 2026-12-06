//! Backend-independent validation for a chain of accepted surface documents.

use std::collections::BTreeMap;
use std::rc::Rc;

use serde::Deserialize;

use super::{Error, State, Surface};

pub const REVISABLE_VERSION: u32 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub surface: String,
    pub revision: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Replacement {
    pub surface: String,
    pub revision: String,
    #[serde(default)]
    pub migrate: Vec<Migration>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Migration {
    pub from: String,
    pub to: String,
}

impl Replacement {
    pub(super) fn validate(&self, surface: &Surface) -> Result<(), Error> {
        if !token(&self.surface) || !token(&self.revision) {
            return Err(Error::new("replacement requires a host surface and revision token"));
        }
        let mut targets = std::collections::BTreeSet::new();
        if self.migrate.len() > surface.limits.state_fields
            || self.migrate.iter().any(|field| {
                !super::validate::identifier(&field.from)
                    || !surface.initial.0.contains_key(&field.to)
                    || !targets.insert(&field.to)
            })
        {
            return Err(Error::new("migration must map existing state to unique writable destinations"));
        }
        Ok(())
    }
}

fn token(value: &str) -> bool {
    value.len() == 32 && value.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

/// One verified snapshot in chronological order. A host supplies scoped identities.
pub struct Revision<L> {
    pub address: Address,
    pub location: L,
    pub plan: Rc<Surface>,
    pub previous: Option<usize>,
}

/// Rebuilt from one visible conversation. Rejected transactions never change the current map.
pub struct Revisions<L> {
    entries: Vec<Revision<L>>,
    current: BTreeMap<String, usize>,
    positions: BTreeMap<L, usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rejection {
    Unsupported,
    Identity,
    Stale,
    Migration,
}

impl<L: Clone + Ord> Default for Revisions<L> {
    fn default() -> Self {
        Self { entries: Vec::new(), current: BTreeMap::new(), positions: BTreeMap::new() }
    }
}

impl<L: Clone + Ord> Revisions<L> {
    pub fn accept(&mut self, location: L, minted: Address, plan: Rc<Surface>) -> Result<usize, Rejection> {
        if !plan.revisable() {
            return Err(Rejection::Unsupported);
        }
        if !token(&minted.surface) || !token(&minted.revision) || self.positions.contains_key(&location) {
            return Err(Rejection::Identity);
        }
        let (surface, previous) = match plan.replacement() {
            Some(target) => {
                let previous = *self.current.get(&target.surface).ok_or(Rejection::Stale)?;
                let old = &self.entries[previous];
                if old.address.revision != target.revision || minted.revision == target.revision {
                    return Err(Rejection::Stale);
                }
                if target.migrate.iter().any(|field| {
                    let old = old.plan.initial.0.get(&field.from);
                    let new = plan.initial.0.get(&field.to);
                    old.zip(new).is_none_or(|(old, new)| old.kind() != new.kind())
                }) {
                    return Err(Rejection::Migration);
                }
                (target.surface.clone(), Some(previous))
            }
            None if self.current.contains_key(&minted.surface) => return Err(Rejection::Identity),
            None => (minted.surface, None),
        };
        let index = self.entries.len();
        self.current.insert(surface.clone(), index);
        self.positions.insert(location.clone(), index);
        self.entries.push(Revision {
            address: Address { surface, revision: minted.revision },
            location,
            plan,
            previous,
        });
        Ok(index)
    }

    pub fn get(&self, index: usize) -> Option<&Revision<L>> {
        self.entries.get(index)
    }

    pub fn position(&self, location: &L) -> Option<usize> {
        self.positions.get(location).copied()
    }

    pub fn is_current(&self, index: usize) -> bool {
        self.get(index).is_some_and(|entry| self.current.get(&entry.address.surface) == Some(&index))
    }

    pub fn newest(&self) -> impl Iterator<Item = &Revision<L>> {
        self.entries.iter().enumerate().rev().filter_map(|(index, entry)| self.is_current(index).then_some(entry))
    }

    /// Recover a revision's state from the most recent local snapshot, then replay declared migrations.
    pub fn state(&self, index: usize, edited: impl Fn(&Revision<L>) -> Option<State>) -> Option<State> {
        let mut path = Vec::new();
        let mut entry = self.get(index)?;
        let mut state = loop {
            if let Some(state) = edited(entry) {
                break state;
            }
            let Some(previous) = entry.previous else {
                break entry.plan.initial();
            };
            path.push(entry);
            entry = self.get(previous)?;
        };
        for entry in path.into_iter().rev() {
            let mut next = entry.plan.initial();
            if let Some(replace) = entry.plan.replacement() {
                for field in &replace.migrate {
                    if let Some(value) = state.0.get(&field.from)
                        && value.allowed(entry.plan.limits)
                        && entry.plan.domains.get(&field.to).is_none_or(|domain| domain.allows(value))
                    {
                        next.0.insert(field.to.clone(), value.clone());
                    }
                }
            }
            state = next;
        }
        Some(state)
    }
}
