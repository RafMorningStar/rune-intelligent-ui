use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use rune::TextEdit;
use rune_parts::live::{Address, Effect, Error, Event, Limits, Revision, State, Surface};

use crate::TimelineHost;
use opencode_kit::model::{Message, Part};

use super::revision::{IndexCache, Location};

const PLANS: usize = 24;
const EDITED_SURFACES: usize = 32;
const FIELD_EDITORS: usize = 16;
const DRAG_INTERVAL: f64 = 1.0 / 120.0;

type Plan = Result<Rc<Surface>, Rc<Error>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Key {
    pub origin: String,
    pub session: String,
    pub row: String,
    pub section: String,
    pub line: usize,
}

impl Key {
    pub(super) fn copy_scope(&self) -> String {
        let mut origin = std::hash::DefaultHasher::new();
        self.origin.hash(&mut origin);
        format!(
            "ui-live/{}/{}/{}/{}/",
            origin.finish(),
            self.session,
            self.section,
            self.line
        )
    }

    pub(super) fn copy_key(&self, id: &str, index: Option<usize>) -> String {
        format!("{}{id}/{index:?}", self.copy_scope())
    }
}

#[derive(Clone)]
pub(super) struct Binding {
    pub key: Rc<Key>,
    pub source: Rc<str>,
    pub surface: Rc<Surface>,
    pub address: Option<Address>,
    pub inherited: Option<Rc<State>>,
}

impl Binding {
    /// Native callbacks can outlive a frame. Only a matching assistant fence in the visible
    /// transcript owns events, including when its session is still active after a rewind.
    pub(super) fn current<S: TimelineHost>(&self, host: &S) -> bool {
        if host.active_session_id() != Some(self.key.session.as_str())
            || host.live_ui_origin() != self.key.origin
        {
            return false;
        }
        let Some((id, ordinal)) = self
            .key
            .row
            .strip_prefix("t-")
            .and_then(|row| row.rsplit_once('-'))
        else {
            return false;
        };
        let Ok(ordinal) = ordinal.parse::<usize>() else {
            return false;
        };
        let present = host.with_transcript(&self.key.session, |transcript| {
            let shown = transcript.visible_len(host.session_revert(&self.key.session));
            let Some(Message::Assistant(assistant)) = transcript.messages[..shown]
                .iter()
                .rev()
                .find(|message| message.id() == id)
            else {
                return false;
            };
            assistant
                .parts
                .iter()
                .filter_map(|part| match part {
                    Part::Text { text } => Some(text),
                    _ => None,
                })
                .nth(ordinal)
                .is_some_and(|text| {
                    rune_parts::live::fence_matches(text, self.key.line, &self.source)
                })
        })
        .unwrap_or(false);
        if !present {
            return false;
        }
        let Some(address) = &self.address else { return !self.surface.revisable() };
        let location = Location::new(&self.key.row, self.key.line, &self.source);
        host.live_ui().and_then(|store| store.revisions(host, &self.key.session)).is_some_and(|index| {
            index.position(&location).is_some_and(|slot| {
                index.is_current(slot) && index.get(slot).is_some_and(|entry| &entry.address == address)
            })
        })
    }
}

struct Edited {
    binding: Binding,
    state: State,
    revision: u64,
    last_drag: Option<f64>,
    editors: BTreeMap<(String, Option<usize>), TextEdit>,
    undo: Option<State>,
}

/// Bounded per-window state for interactive surfaces, independent of mounted timeline rows.
#[derive(Default)]
pub struct Store {
    plans: RefCell<VecDeque<(Rc<str>, Plan)>>,
    edited: VecDeque<Edited>,
    revision: u64,
    detached_editor: TextEdit,
    pub(super) revisions: IndexCache,
}

impl Store {
    pub(super) fn plan(&self, source: &str) -> (Rc<str>, Plan) {
        let mut plans = self.plans.borrow_mut();
        if let Some(at) = plans
            .iter()
            .position(|(cached, _)| cached.as_ref() == source)
            && let Some(entry) = plans.remove(at)
        {
            plans.push_back(entry.clone());
            return entry;
        }
        let entry = (
            Rc::from(source),
            Surface::parse(source, Limits::CHAT)
                .map(Rc::new)
                .map_err(Rc::new),
        );
        plans.push_back(entry.clone());
        if plans.len() > PLANS {
            plans.pop_front();
        }
        entry
    }

    pub(crate) fn row_revision(&self, origin: &str, session: &str, row: &str) -> u64 {
        let mut hash = std::hash::DefaultHasher::new();
        for edit in &self.edited {
            if edit.binding.key.origin == origin
                && edit.binding.key.session == session
                && edit.binding.key.row == row
            {
                edit.revision.hash(&mut hash);
            }
        }
        hash.finish()
    }

    pub(super) fn state(&self, binding: &Binding) -> State {
        self.find(binding).map_or_else(|| binding.start(), |edit| edit.state.clone())
    }

    pub(super) fn edited_revision(&self, scope: &Key, entry: &Revision<Location>) -> Option<State> {
        self.edited.iter().find(|edit| edit.binding.key.origin == scope.origin
            && edit.binding.key.session == scope.session
            && edit.binding.address.as_ref() == Some(&entry.address)).map(|edit| edit.state.clone())
    }

    pub(super) fn revision(&self, binding: &Binding) -> u64 {
        self.find(binding).map_or(0, |edit| edit.revision)
    }

    pub(super) fn editor(
        &self,
        binding: &Binding,
        id: &str,
        index: Option<usize>,
    ) -> Option<&TextEdit> {
        self.find(binding)?.editors.get(&(id.to_owned(), index))
    }

    pub(super) fn detached_editor(&mut self) -> &mut TextEdit {
        self.detached_editor = TextEdit::default();
        &mut self.detached_editor
    }

    pub(super) fn editor_mut(
        &mut self,
        binding: &Binding,
        id: &str,
        index: Option<usize>,
        initial: &str,
    ) -> &mut TextEdit {
        let edit = self.visit(binding);
        let key = (id.to_owned(), index);
        if edit.editors.len() >= FIELD_EDITORS && !edit.editors.contains_key(&key) {
            edit.editors.pop_first();
        }
        edit.editors
            .entry(key)
            .or_insert_with(|| TextEdit::new(initial))
    }

    pub(super) fn editor_changed(&mut self, binding: &Binding) {
        self.revision = self.revision.wrapping_add(1);
        let revision = self.revision;
        self.visit(binding).revision = revision;
    }

    pub(super) fn can_undo(&self, binding: &Binding) -> bool {
        self.find(binding).is_some_and(|edit| edit.undo.is_some())
    }

    pub(super) fn undo(&mut self, binding: &Binding) -> bool {
        let Some(previous) = self.find(binding).and_then(|edit| edit.undo.clone()) else { return false };
        self.revision = self.revision.wrapping_add(1);
        let revision = self.revision;
        let edit = self.visit(binding);
        edit.state = previous;
        edit.revision = revision;
        edit.undo = None;
        edit.editors.clear();
        true
    }

    pub(super) fn dispatch(
        &mut self,
        binding: &Binding,
        id: &str,
        index: Option<usize>,
        event: Event,
        drag_at: Option<f64>,
    ) -> Effect {
        if let Some(now) = drag_at
            && self
                .find(binding)
                .and_then(|entry| entry.last_drag)
                .is_some_and(|previous| now - previous < DRAG_INTERVAL)
        {
            return Effect::None;
        }
        let mut state = self.state(binding);
        let previous = binding.address.as_ref().map(|_| state.clone());
        let clear_editors = matches!(event, Event::Press | Event::Choose(_));
        let effect = binding.surface.dispatch(&mut state, id, index, event);
        if effect == Effect::Changed {
            self.revision = self.revision.wrapping_add(1);
            let revision = self.revision;
            let edit = self.visit(binding);
            edit.state = state;
            edit.undo = previous;
            edit.revision = revision;
            if let Some(now) = drag_at {
                edit.last_drag = Some(now);
            }
            // The model is authoritative after a reset or a button that also writes text state.
            if clear_editors {
                edit.editors.clear();
            }
        }
        effect
    }

    fn find(&self, binding: &Binding) -> Option<&Edited> {
        self.edited.iter().find(|entry| {
            entry.binding.key == binding.key && entry.binding.source == binding.source
        })
    }

    fn visit(&mut self, binding: &Binding) -> &mut Edited {
        let existing = self
            .edited
            .iter()
            .position(|entry| entry.binding.key == binding.key)
            .and_then(|at| self.edited.remove(at));
        let entry = existing
            .filter(|entry| entry.binding.source == binding.source)
            .unwrap_or_else(|| Edited {
                binding: binding.clone(),
                state: binding.start(),
                revision: 0,
                last_drag: None,
                editors: BTreeMap::new(),
                undo: None,
            });
        if self.edited.len() >= EDITED_SURFACES {
            self.edited.pop_front();
        }
        self.edited.push_back_mut(entry)
    }
}

impl Binding {
    fn start(&self) -> State {
        self.inherited.as_deref().cloned().unwrap_or_else(|| self.surface.initial())
    }
}
