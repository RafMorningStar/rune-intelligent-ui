use std::collections::{BTreeMap, BTreeSet};

use super::expr::{Expr, Kind, TypeContext, Value};
use super::schema::{Action, Document, Edge, Node, Vertex};
use super::{Error, Limits};

type Initial = BTreeMap<String, Value>;
type Domains = BTreeMap<String, Domain>;

#[derive(Debug, PartialEq)]
pub(super) enum Domain {
    Slider { min: f64, max: f64, step: f64 },
    Options(Vec<String>),
    Input,
}

impl Domain {
    pub fn allows(&self, value: &Value) -> bool {
        match (self, value) {
            (Self::Slider { min, max, step }, Value::Number(value)) => {
                let ticks = (value - min) / step;
                let last = (max - min) / step;
                (-1e-7..=last + 1e-7).contains(&ticks) && (ticks - ticks.round()).abs() <= 1e-7
            }
            (Self::Options(options), Value::Text(text)) => options.contains(text),
            (Self::Input, Value::Text(text)) => !text.contains(['\r', '\n']),
            _ => false,
        }
    }
}

pub(super) struct Validator {
    limits: Limits,
    names: BTreeMap<String, Kind>,
    initial: Initial,
    domains: Domains,
    ids: BTreeSet<String>,
    rendered: usize,
}

impl Validator {
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            names: BTreeMap::new(),
            initial: BTreeMap::new(),
            domains: BTreeMap::new(),
            ids: BTreeSet::new(),
            rendered: 0,
        }
    }

    pub fn document(mut self, document: &Document) -> Result<(Initial, Domains), Error> {
        if document.state.len() + document.derived.len() > self.limits.state_fields {
            return Err(Error::new("too many state and derived values"));
        }
        for entry in &document.state {
            if !entry.initial.allowed(self.limits) {
                return Err(Error::new("initial state exceeds its value limit"));
            }
            self.declare(&entry.id, entry.initial.kind())?;
            self.initial.insert(entry.id.clone(), entry.initial.clone());
        }
        for entry in &document.derived {
            let kind = entry.value.kind(&self.context(false)).map_err(Error::new)?;
            self.declare(&entry.id, kind)?;
        }
        self.node(&document.root, 1, false)?;
        Ok((self.initial, self.domains))
    }

    fn context(&self, indexed: bool) -> TypeContext<'_> {
        TypeContext {
            names: &self.names,
            indexed,
            loops: 0,
            limits: self.limits,
        }
    }

    fn declare(&mut self, id: &str, kind: Kind) -> Result<(), Error> {
        if !identifier(id) || self.names.insert(id.to_owned(), kind).is_some() {
            return Err(Error::new("invalid or duplicate state identifier"));
        }
        Ok(())
    }

    fn node(&mut self, node: &Node, depth: usize, indexed: bool) -> Result<(), Error> {
        let (id, when) = node.identity();
        if !identifier(id) || !self.ids.insert(id.to_owned()) {
            return Err(Error::new("invalid or duplicate component identifier"));
        }
        if self.ids.len() > self.limits.nodes || depth > self.limits.depth {
            return Err(Error::new(
                "component tree exceeds its size or nesting limit",
            ));
        }
        let multiplier = if indexed {
            self.limits.collection_items
        } else {
            1
        };
        let building = match node {
            Node::Bars { .. } => self.limits.collection_items.saturating_add(1),
            Node::Plot { series, .. } => self
                .limits
                .collection_items
                .saturating_mul(series.len())
                .saturating_add(1),
            Node::Choice { options, .. } => options.len().saturating_add(1),
            Node::Tree { .. } => 1 + 2 * super::tree::TREE_SLOTS,
            Node::Graph { nodes, edges, .. } => {
                nodes.len().saturating_add(edges.len()).saturating_add(1)
            }
            _ => 1,
        };
        self.rendered = self
            .rendered
            .saturating_add(multiplier.saturating_mul(building));
        if self.rendered > self.limits.repeated_nodes {
            return Err(Error::new(
                "expanded component tree exceeds its rendering budget",
            ));
        }
        if let Some(when) = when {
            self.expect(when, Kind::Bool, indexed)?;
        }
        let result = match node {
            Node::Column { children, .. } | Node::Row { children, .. } => {
                self.children(children, depth, indexed)
            }
            Node::Grid {
                columns, children, ..
            } => {
                if !(1..=4).contains(columns) {
                    return Err(Error::new("grid columns must be from 1 to 4"));
                }
                self.children(children, depth, indexed)
            }
            Node::Section {
                children, label, ..
            } => {
                self.label(label)?;
                self.children(children, depth, indexed)
            }
            Node::Text {
                value,
                role: super::TextRole::Math,
                ..
            } => self.expect(value, Kind::Text, indexed),
            Node::Text { value, .. } => value
                .kind(&self.context(indexed))
                .map(|_| ())
                .map_err(Error::new),
            Node::Divider { .. } => Ok(()),
            Node::Slider {
                label,
                state,
                min,
                max,
                step,
                ..
            } => {
                self.label(label)?;
                let ticks = (max - min) / step;
                if !(-1e6..=1e6).contains(min)
                    || !(-1e6..=1e6).contains(max)
                    || *step < 1e-6
                    || !(1.0..=10_000.000_000_1).contains(&ticks)
                    || (ticks - ticks.round()).abs() > 1e-7
                    || (*max as f32 - *min as f32) / (ticks as f32)
                        < f32::EPSILON * (*min as f32).abs().max((*max as f32).abs())
                {
                    return Err(Error::new(
                        "slider requires a finite, usable range divided into whole steps",
                    ));
                }
                self.bind(
                    state,
                    Kind::Number,
                    Some(Domain::Slider {
                        min: *min,
                        max: *max,
                        step: *step,
                    }),
                )
            }
            Node::Toggle { label, state, .. } => {
                self.label(label)?;
                self.bind(state, Kind::Bool, None)
            }
            Node::Input { label, state, .. } => {
                self.label(label)?;
                if indexed || matches!(self.domains.get(state), Some(Domain::Input)) {
                    return Err(Error::new(
                        "text inputs need their own state outside a repeat",
                    ));
                }
                self.bind(state, Kind::Text, Some(Domain::Input))
            }
            Node::Choice {
                label,
                state,
                options,
                ..
            } => {
                self.label(label)?;
                if options.is_empty()
                    || options.len() > 8
                    || options.iter().collect::<BTreeSet<_>>().len() != options.len()
                {
                    return Err(Error::new("choice requires one to eight unique options"));
                }
                for option in options {
                    self.label(option)?;
                }
                self.bind(state, Kind::Text, Some(Domain::Options(options.clone())))
            }
            Node::Button { label, action, .. } => {
                self.label(label)?;
                match action {
                    Action::Set { state, value } => {
                        let kind = self
                            .initial
                            .get(state)
                            .ok_or_else(|| Error::new("action target must be writable state"))?
                            .kind();
                        self.expect(value, kind, indexed)
                    }
                    Action::Reset => Ok(()),
                    Action::Copy { value } | Action::FollowUp { value } => {
                        self.expect(value, Kind::Text, indexed)
                    }
                }
            }
            Node::Bars {
                label,
                count,
                value,
                selected,
                highlight,
                ..
            } => {
                self.label(label)?;
                self.expect(count, Kind::Number, indexed)?;
                self.expect(value, Kind::Number, true)?;
                if let Some(selected) = selected {
                    self.expect(selected, Kind::Number, indexed)?;
                }
                if let Some(highlight) = highlight {
                    self.expect(highlight, Kind::Bool, true)?;
                }
                Ok(())
            }
            Node::Plot {
                label,
                x_label,
                y_label,
                count,
                series,
                selected,
                ..
            } => {
                self.label(label)?;
                self.label(x_label)?;
                self.label(y_label)?;
                self.expect(count, Kind::Number, indexed)?;
                if series.is_empty() || series.len() > 3 {
                    return Err(Error::new("plot needs one to three series"));
                }
                for line in series {
                    self.label(&line.label)?;
                    self.expect(&line.value, Kind::Number, true)?;
                }
                if let Some(selected) = selected {
                    self.expect(selected, Kind::Number, indexed)?;
                }
                Ok(())
            }
            Node::Graph {
                label,
                state,
                nodes,
                edges,
                ..
            } => {
                self.label(label)?;
                self.graph(state.as_deref(), nodes, edges, indexed)
            }
            Node::Tree {
                label,
                value,
                target,
                steps,
                ..
            } => {
                self.label(label)?;
                self.expect(value, Kind::Tree, indexed)?;
                if let Some(target) = target {
                    self.expect(target, Kind::Number, indexed)?;
                }
                if let Some(steps) = steps {
                    self.expect(steps, Kind::Number, indexed)?;
                }
                Ok(())
            }
            Node::Repeat { count, child, .. } => {
                if indexed {
                    return Err(Error::new("repeat components cannot be nested"));
                }
                self.expect(count, Kind::Number, false)?;
                self.node(child, depth + 1, true)
            }
        };
        result.map_err(|err| Error::new(format!("{id}: {}", err.message)))
    }

    fn graph(
        &mut self,
        state: Option<&str>,
        nodes: &[Vertex],
        edges: &[Edge],
        indexed: bool,
    ) -> Result<(), Error> {
        if nodes.is_empty()
            || nodes.len() > self.limits.collection_items.min(24)
            || edges.len() > 40
        {
            return Err(Error::new("graph exceeds its node or edge budget"));
        }
        let mut ids = BTreeSet::new();
        let mut cells = BTreeSet::new();
        for node in nodes {
            self.label(&node.label)?;
            if !identifier(&node.id) || !ids.insert(node.id.as_str()) {
                return Err(Error::new("graph node identifiers must be unique"));
            }
            if node.column > 3 || node.row > 7 || !cells.insert((node.column, node.row)) {
                return Err(Error::new(
                    "graph nodes require distinct cells in the four-column, eight-row grid",
                ));
            }
            if let Some(condition) = &node.when {
                self.expect(condition, Kind::Bool, indexed)?;
            }
        }
        let mut routes = BTreeSet::new();
        for edge in edges {
            if let Some(condition) = &edge.when {
                self.expect(condition, Kind::Bool, indexed)?;
            }
            if edge.from == edge.to
                || !ids.contains(edge.from.as_str())
                || !ids.contains(edge.to.as_str())
                || !routes.insert((edge.from.as_str(), edge.to.as_str()))
            {
                return Err(Error::new(
                    "graph edges require distinct valid endpoints and may appear once per direction",
                ));
            }
        }
        if let Some(state) = state {
            let options = std::iter::once(String::new())
                .chain(ids.into_iter().map(str::to_owned))
                .collect();
            self.bind(state, Kind::Text, Some(Domain::Options(options)))?;
        }
        Ok(())
    }

    fn children(&mut self, children: &[Node], depth: usize, indexed: bool) -> Result<(), Error> {
        for child in children {
            self.node(child, depth + 1, indexed)?;
        }
        Ok(())
    }

    fn label(&self, label: &str) -> Result<(), Error> {
        if label.trim().is_empty()
            || label.len() > self.limits.text_bytes.min(120)
            || label.chars().any(|ch| {
                ch.is_control() || matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
        {
            return Err(Error::new("label must be short, nonempty plain text"));
        }
        Ok(())
    }

    fn expect(&self, expr: &Expr, kind: Kind, indexed: bool) -> Result<(), Error> {
        if expr.kind(&self.context(indexed)).map_err(Error::new)? != kind {
            return Err(Error::new("expression has the wrong type"));
        }
        Ok(())
    }

    fn bind(&mut self, state: &str, kind: Kind, domain: Option<Domain>) -> Result<(), Error> {
        let initial = self
            .initial
            .get(state)
            .ok_or_else(|| Error::new("control target must be writable state"))?;
        if initial.kind() != kind {
            return Err(Error::new("control target has the wrong type"));
        }
        if let Some(domain) = domain {
            if !domain.allows(initial)
                || self
                    .domains
                    .get(state)
                    .is_some_and(|existing| *existing != domain)
            {
                return Err(Error::new(
                    "controls sharing state must agree on its permitted values",
                ));
            }
            self.domains.insert(state.to_owned(), domain);
        }
        Ok(())
    }
}

pub(super) fn identifier(id: &str) -> bool {
    let mut bytes = id.bytes();
    id.len() <= 48
        && bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        && bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
