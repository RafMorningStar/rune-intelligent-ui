//! Versioned, bounded interactive surfaces for `ui-live` fences.

mod expr;
mod fence;
mod revision;
mod schema;
mod tree;
mod validate;

use std::collections::BTreeMap;

pub use expr::{Expr, Value};
pub use fence::fence_matches;
pub use revision::{Address, Migration, REVISABLE_VERSION, Rejection, Replacement, Revision, Revisions};
pub use schema::{Action, Edge, Mark, Node, Series, TextRole, Vertex};
pub use tree::Tree;
use validate::{Domain, Validator};

pub const LANG: &str = "ui-live";
pub const VERSION: u32 = 1;

pub const GENERATION_HINT: &str = include_str!("../../../../skills/rune-ui/HINT.md");

/// App capability context, delivered through OpenCode's model text channel.
pub fn with_generation_hint(text: &str) -> String {
    format!(
        "<rune-capability>\n{}</rune-capability>\n\n{text}",
        GENERATION_HINT
    )
}

/// The structural schema is derived from the same types used to decode a surface.
#[cfg(feature = "schema")]
pub fn json_schema() -> schemars::Schema {
    schemars::schema_for!(schema::Document)
}

/// Host limits for one document and each evaluation pass. Lower these for embedded surfaces.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub source_bytes: usize,
    pub nodes: usize,
    pub depth: usize,
    pub state_fields: usize,
    pub text_bytes: usize,
    pub collection_items: usize,
    pub repeated_nodes: usize,
    pub expression_nodes: usize,
    pub expression_depth: usize,
    pub evaluation_steps: usize,
}

impl Limits {
    pub const CHAT: Self = Self {
        source_bytes: 48 * 1024,
        nodes: 96,
        depth: 10,
        state_fields: 32,
        text_bytes: 1024,
        collection_items: 64,
        repeated_nodes: 256,
        expression_nodes: 64,
        expression_depth: 12,
        evaluation_steps: 40_000,
    };
}

#[derive(Debug)]
pub struct Error {
    pub line: usize,
    pub message: String,
    pub stage: ValidationStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationStage {
    Structure,
    Semantics,
    Resource,
}

impl ValidationStage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Structure => "structure",
            Self::Semantics => "semantics",
            Self::Resource => "resource",
        }
    }
}

impl Error {
    fn new(message: impl Into<String>) -> Self {
        Self {
            line: 1,
            message: message.into(),
            stage: ValidationStage::Semantics,
        }
    }

    fn resource(message: &'static str) -> Self {
        Self { stage: ValidationStage::Resource, ..Self::new(message) }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// A validated document. It owns its schema and is independent of the host and the GPU.
#[derive(Debug)]
pub struct Surface {
    version: u32,
    replacement: Option<Replacement>,
    root: Node,
    initial: State,
    derived: Vec<schema::Derived>,
    domains: BTreeMap<String, Domain>,
    limits: Limits,
}

/// Only writable state is stored. Derived values are recalculated in declaration order.
#[derive(Clone, Debug, PartialEq)]
pub struct State(BTreeMap<String, Value>);

pub struct Frame<'a> {
    surface: &'a Surface,
    values: BTreeMap<String, Value>,
    budget: usize,
}

impl<'a> Frame<'a> {
    pub fn get(&self, state: &str) -> Option<&Value> {
        self.values.get(state)
    }

    pub fn evaluate(&mut self, expression: &Expr, index: Option<usize>) -> Option<Value> {
        expression.evaluate(&self.values, index, self.surface.limits, &mut self.budget)
    }

    pub fn visible(&mut self, node: &Node, index: Option<usize>) -> bool {
        node.identity()
            .1
            .is_none_or(|expr| self.evaluate(expr, index) == Some(Value::Bool(true)))
    }

    pub fn count(&mut self, expression: &Expr, index: Option<usize>) -> usize {
        let value = self
            .evaluate(expression, index)
            .and_then(|value| value.number())
            .unwrap_or_default();
        value.clamp(0.0, self.surface.limits.collection_items as f64) as usize
    }

    fn target(
        &mut self,
        node: &'a Node,
        id: &str,
        index: Option<usize>,
        requested: Option<usize>,
    ) -> Option<&'a Node> {
        if !self.visible(node, index) {
            return None;
        }
        if node.identity().0 == id && index == requested {
            return Some(node);
        }
        match node {
            Node::Column { children, .. }
            | Node::Row { children, .. }
            | Node::Section { children, .. }
            | Node::Grid { children, .. } => children
                .iter()
                .find_map(|child| self.target(child, id, index, requested)),
            Node::Repeat { count, child, .. } => {
                let index = requested.filter(|requested| *requested < self.count(count, index))?;
                self.target(child, id, Some(index), requested)
            }
            _ => None,
        }
    }
}

/// A user input from a mounted native element. The action is always taken from the schema.
#[derive(Debug)]
pub enum Event {
    Slide(f64),
    Toggle,
    Edit(String),
    Choose(usize),
    SelectVertex(usize),
    Press,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Changed,
    Copy(String),
    DraftFollowUp(String),
}

impl Surface {
    pub fn parse(source: &str, limits: Limits) -> Result<Self, Error> {
        if source.len() > limits.source_bytes {
            return Err(Error::resource("surface exceeds the payload limit"));
        }
        if !bounded_json_depth(source) {
            return Err(Error::resource("JSON nesting exceeds the wire limit of 64"));
        }
        let document: schema::Document = serde_json::from_str(source).map_err(|error| Error {
            line: error.line().max(1),
            stage: ValidationStage::Structure,
            message: format!(
                "invalid JSON or surface schema near column {}",
                error.column()
            ),
        })?;
        if !matches!(document.version, VERSION | REVISABLE_VERSION) {
            return Err(Error::new("unsupported surface version"));
        }
        if document.replace.is_some() && document.version != REVISABLE_VERSION {
            return Err(Error::new("replacement requires surface version 2"));
        }
        let (initial, domains) = Validator::new(limits).document(&document)?;
        let surface = Self {
            version: document.version,
            replacement: document.replace,
            root: document.root,
            initial: State(initial),
            derived: document.derived,
            domains,
            limits,
        };
        if let Some(replacement) = &surface.replacement {
            replacement.validate(&surface)?;
        }
        Ok(surface)
    }

    pub fn revisable(&self) -> bool {
        self.version == REVISABLE_VERSION
    }

    pub fn replacement(&self) -> Option<&Replacement> {
        self.replacement.as_ref()
    }

    /// A bounded list of field names for app capability context. Values stay on the host.
    pub fn state_fields(&self) -> impl Iterator<Item = &str> {
        self.initial.0.keys().map(String::as_str)
    }

    /// An explicitly saved snapshot contains finite numbers and booleans only.
    pub fn saved_settings(&self, state: &State) -> serde_json::Value {
        serde_json::Value::Object(state.0.iter().filter_map(|(key, value)| {
            let value = match value {
                Value::Number(value) => serde_json::Number::from_f64(*value).map(serde_json::Value::Number),
                Value::Bool(value) => Some(serde_json::Value::Bool(*value)),
                _ => None,
            }?;
            Some((key.clone(), value))
        }).collect())
    }

    pub fn restore_settings(&self, state: &mut State, saved: &serde_json::Value) {
        let Some(saved) = saved.as_object().filter(|fields| fields.len() <= self.limits.state_fields) else { return };
        for (key, previous) in &mut state.0 {
            let Some(value) = saved.get(key).and_then(|stored| match previous {
                Value::Number(_) => stored.as_f64().map(Value::Number),
                Value::Bool(_) => stored.as_bool().map(Value::Bool),
                _ => None,
            }) else { continue };
            if value.allowed(self.limits) && self.domains.get(key).is_none_or(|domain| domain.allows(&value)) {
                *previous = value;
            }
        }
    }

    pub fn root(&self) -> &Node {
        &self.root
    }

    pub fn initial(&self) -> State {
        self.initial.clone()
    }

    pub fn frame<'a>(&'a self, state: &State) -> Frame<'a> {
        let mut frame = Frame {
            surface: self,
            values: state.0.clone(),
            budget: self.limits.evaluation_steps,
        };
        for computed in &self.derived {
            if let Some(value) = frame.evaluate(&computed.value, None) {
                frame.values.insert(computed.id.clone(), value);
            }
        }
        frame
    }

    pub fn dispatch(
        &self,
        state: &mut State,
        id: &str,
        index: Option<usize>,
        event: Event,
    ) -> Effect {
        let mut frame = self.frame(state);
        let Some(node) = frame.target(&self.root, id, None, index) else {
            return Effect::None;
        };
        let (target, value) = match (node, event) {
            (
                Node::Slider {
                    state: key,
                    min,
                    step,
                    ..
                },
                Event::Slide(value),
            ) if value.is_finite() => (
                key,
                Value::Number(min + ((value - min) / step).round() * step),
            ),
            (Node::Toggle { state: key, .. }, Event::Toggle) => match state.0.get(key) {
                Some(Value::Bool(old)) => (key, Value::Bool(!old)),
                _ => return Effect::None,
            },
            (Node::Input { state, .. }, Event::Edit(text)) => (state, Value::Text(text)),
            (Node::Choice { state, options, .. }, Event::Choose(choice)) => {
                let Some(text) = options.get(choice) else {
                    return Effect::None;
                };
                (state, Value::Text(text.clone()))
            }
            (
                Node::Graph {
                    state: Some(state),
                    nodes,
                    ..
                },
                Event::SelectVertex(at),
            ) => {
                let Some(vertex) = nodes.get(at) else {
                    return Effect::None;
                };
                if vertex.when.as_ref().is_some_and(|condition| {
                    frame.evaluate(condition, index) != Some(Value::Bool(true))
                }) {
                    return Effect::None;
                }
                (state, Value::Text(vertex.id.clone()))
            }
            (
                Node::Button {
                    action: Action::Set { state, value },
                    ..
                },
                Event::Press,
            ) => {
                let Some(value) = frame.evaluate(value, index) else {
                    return Effect::None;
                };
                (state, value)
            }
            (
                Node::Button {
                    action: Action::Reset,
                    ..
                },
                Event::Press,
            ) => {
                if *state == self.initial {
                    return Effect::None;
                }
                *state = self.initial();
                return Effect::Changed;
            }
            (
                Node::Button {
                    action: Action::Copy { value },
                    ..
                },
                Event::Press,
            ) => {
                return match frame.evaluate(value, index) {
                    Some(Value::Text(text)) if !text.is_empty() => Effect::Copy(text),
                    _ => Effect::None,
                };
            }
            (
                Node::Button {
                    action: Action::FollowUp { value },
                    ..
                },
                Event::Press,
            ) => {
                return match frame.evaluate(value, index) {
                    Some(Value::Text(text)) if !text.trim().is_empty() => {
                        Effect::DraftFollowUp(text)
                    }
                    _ => Effect::None,
                };
            }
            _ => return Effect::None,
        };
        let Some(previous) = state.0.get_mut(target) else {
            return Effect::None;
        };
        if previous.kind() != value.kind()
            || *previous == value
            || !value.allowed(self.limits)
            || self
                .domains
                .get(target)
                .is_some_and(|domain| !domain.allows(&value))
        {
            return Effect::None;
        }
        *previous = value;
        Effect::Changed
    }
}

/// Bound the recursive Serde decode before it creates an untrusted document tree.
fn bounded_json_depth(source: &str) -> bool {
    enum Scan {
        Value,
        String,
        Escaped,
    }
    let mut scan = Scan::Value;
    let mut depth = 0usize;
    for byte in source.bytes() {
        match (&scan, byte) {
            (Scan::String, b'\\') => scan = Scan::Escaped,
            (Scan::String, b'"') => scan = Scan::Value,
            (Scan::Escaped, _) => scan = Scan::String,
            (Scan::Value, b'"') => scan = Scan::String,
            (Scan::Value, b'[' | b'{') => {
                depth += 1;
                if depth > 64 {
                    return false;
                }
            }
            (Scan::Value, b']' | b'}') => {
                let Some(next) = depth.checked_sub(1) else {
                    return true;
                };
                depth = next;
            }
            _ => {}
        }
    }
    true
}
