use serde::Deserialize;

use super::{Replacement, expr::{Expr, Value}};

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    pub version: u32,
    #[serde(default)]
    pub replace: Option<Replacement>,
    #[serde(default)]
    pub state: Vec<Variable>,
    #[serde(default)]
    pub derived: Vec<Derived>,
    pub root: Node,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(super) struct Variable {
    pub id: String,
    pub initial: Value,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(super) struct Derived {
    pub id: String,
    pub value: Expr,
}

/// Common fields are repeated per variant so unknown fields are rejected by Serde.
#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "component", rename_all = "snake_case", deny_unknown_fields)]
pub enum Node {
    Column {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        children: Vec<Node>,
    },
    Row {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        children: Vec<Node>,
    },
    Grid {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        columns: usize,
        children: Vec<Node>,
    },
    Section {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        children: Vec<Node>,
    },
    Text {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        value: Expr,
        #[serde(default)]
        role: TextRole,
    },
    Divider {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
    },
    Slider {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        state: String,
        min: f64,
        max: f64,
        step: f64,
    },
    Toggle {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        state: String,
    },
    Input {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        state: String,
    },
    Choice {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        state: String,
        options: Vec<String>,
    },
    Button {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        action: Action,
    },
    Bars {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        count: Expr,
        value: Expr,
        #[serde(default)]
        selected: Option<Expr>,
        #[serde(default)]
        highlight: Option<Expr>,
    },
    Plot {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        x_label: String,
        y_label: String,
        count: Expr,
        series: Vec<Series>,
        #[serde(default)]
        selected: Option<Expr>,
    },
    Graph {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        #[serde(default)]
        state: Option<String>,
        nodes: Vec<Vertex>,
        edges: Vec<Edge>,
    },
    Tree {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        label: String,
        value: Expr,
        #[serde(default)]
        target: Option<Expr>,
        #[serde(default)]
        steps: Option<Expr>,
    },
    Repeat {
        id: String,
        #[serde(default)]
        when: Option<Expr>,
        count: Expr,
        child: Box<Node>,
    },
}

impl Node {
    pub(super) fn identity(&self) -> (&str, Option<&Expr>) {
        match self {
            Self::Column { id, when, .. }
            | Self::Row { id, when, .. }
            | Self::Section { id, when, .. }
            | Self::Grid { id, when, .. }
            | Self::Text { id, when, .. }
            | Self::Divider { id, when }
            | Self::Slider { id, when, .. }
            | Self::Toggle { id, when, .. }
            | Self::Input { id, when, .. }
            | Self::Choice { id, when, .. }
            | Self::Button { id, when, .. }
            | Self::Bars { id, when, .. }
            | Self::Plot { id, when, .. }
            | Self::Graph { id, when, .. }
            | Self::Tree { id, when, .. }
            | Self::Repeat { id, when, .. } => (id, when.as_ref()),
        }
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Set { state: String, value: Expr },
    Reset,
    Copy { value: Expr },
    FollowUp { value: Expr },
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Vertex {
    pub id: String,
    pub label: String,
    pub column: u8,
    pub row: u8,
    #[serde(default)]
    pub when: Option<Expr>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub when: Option<Expr>,
}

#[derive(Clone, Copy, Default, Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum TextRole {
    #[default]
    Body,
    Heading,
    Caption,
    Metric,
    Math,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Bar,
    Line,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Series {
    pub label: String,
    pub mark: Mark,
    pub value: Expr,
}
