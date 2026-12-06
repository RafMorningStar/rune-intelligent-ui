use std::collections::BTreeMap;

use serde::Deserialize;

use super::{Limits, Tree};

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
    Tree(Tree),
    Numbers(Vec<f64>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Bool,
    Number,
    Text,
    Tree,
    Numbers,
}

impl Value {
    pub(super) fn kind(&self) -> Kind {
        match self {
            Self::Bool(_) => Kind::Bool,
            Self::Number(_) => Kind::Number,
            Self::Text(_) => Kind::Text,
            Self::Tree(_) => Kind::Tree,
            Self::Numbers(_) => Kind::Numbers,
        }
    }

    pub(super) fn allowed(&self, limits: Limits) -> bool {
        match self {
            Self::Bool(_) => true,
            Self::Number(n) => n.is_finite(),
            Self::Text(s) => s.len() <= limits.text_bytes && s.chars().all(text_character),
            Self::Tree(tree) => tree.slots().len() <= limits.collection_items && tree.valid(),
            Self::Numbers(list) => {
                list.len() <= limits.collection_items && list.iter().all(|n| n.is_finite())
            }
        }
    }

    pub fn display(&self) -> String {
        match self {
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => format!("{n}"),
            Self::Text(s) => s.clone(),
            Self::Numbers(list) => list
                .iter()
                .map(compact_number)
                .collect::<Vec<_>>()
                .join(", "),
            Self::Tree(tree) => tree
                .slots()
                .iter()
                .flatten()
                .map(compact_number)
                .collect::<Vec<_>>()
                .join(", "),
        }
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }
}

fn compact_number(n: &f64) -> String {
    if *n != 0.0 && !(0.0001..1e6).contains(&n.abs()) {
        format!("{n:.4e}")
    } else {
        format!("{n:.6}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

pub(super) fn text_character(c: char) -> bool {
    !c.is_control() || matches!(c, '\n' | '\r' | '\t')
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Expr {
    Literal {
        value: Value,
    },
    State {
        name: String,
    },
    Index,
    RangeIndex {
        #[serde(default)]
        outer: usize,
    },
    Range {
        count: Box<Expr>,
        value: Box<Expr>,
    },
    Filter {
        values: Box<Expr>,
        when: Box<Expr>,
    },
    Lookup {
        index: Box<Expr>,
        items: Vec<Expr>,
    },
    If {
        condition: Box<Expr>,
        then: Box<Expr>,
        otherwise: Box<Expr>,
    },
    Call {
        function: Function,
        args: Vec<Expr>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Function {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Exp,
    Factorial,
    Min,
    Max,
    Floor,
    Ceil,
    Sqrt,
    Mod,
    At,
    SetAt,
    Count,
    Sum,
    Eq,
    Less,
    Not,
    And,
    Or,
    Fixed,
    Scientific,
    Concat,
    Length,
    AsciiIdentifier,
    IsNumber,
    ParseNumber,
    TreeInsert,
    TreeRemove,
    TreeSearchLength,
}

impl Function {
    fn signature(self) -> (&'static [Kind], Kind) {
        use Kind::{Bool, Number, Numbers, Text, Tree};
        match self {
            Self::Add
            | Self::Sub
            | Self::Mul
            | Self::Div
            | Self::Pow
            | Self::Min
            | Self::Max
            | Self::Mod => (&[Number, Number], Number),
            Self::Exp | Self::Factorial | Self::Floor | Self::Ceil | Self::Sqrt => {
                (&[Number], Number)
            }
            Self::At => (&[Numbers, Number], Number),
            Self::SetAt => (&[Numbers, Number, Number], Numbers),
            Self::Count | Self::Sum => (&[Numbers], Number),
            Self::Less => (&[Number, Number], Bool),
            Self::Not => (&[Bool], Bool),
            Self::And | Self::Or => (&[Bool, Bool], Bool),
            Self::Fixed | Self::Scientific => (&[Number, Number], Text),
            Self::Concat => (&[Text, Text], Text),
            Self::Length => (&[Text], Number),
            Self::AsciiIdentifier | Self::IsNumber => (&[Text], Bool),
            Self::ParseNumber => (&[Text], Number),
            Self::TreeInsert | Self::TreeRemove => (&[Tree, Number], Tree),
            Self::TreeSearchLength => (&[Tree, Number], Number),
            // Equality is polymorphic and checked separately.
            Self::Eq => unreachable!(),
        }
    }

    fn apply(self, args: &[Value], budget: &mut usize) -> Option<Value> {
        use Value::{Bool, Number, Numbers, Text, Tree};
        let value = match (self, args) {
            (Self::Add, [Number(a), Number(b)]) => Number(a + b),
            (Self::Sub, [Number(a), Number(b)]) => Number(a - b),
            (Self::Mul, [Number(a), Number(b)]) => Number(a * b),
            (Self::Div, [Number(a), Number(b)]) if *b != 0.0 => Number(a / b),
            (Self::Pow, [Number(a), Number(b)]) => Number(a.powf(*b)),
            (Self::Min, [Number(a), Number(b)]) => Number(a.min(*b)),
            (Self::Max, [Number(a), Number(b)]) => Number(a.max(*b)),
            (Self::Exp, [Number(a)]) => Number(a.exp()),
            (Self::Floor, [Number(a)]) => Number(a.floor()),
            (Self::Ceil, [Number(a)]) => Number(a.ceil()),
            (Self::Sqrt, [Number(a)]) if *a >= 0.0 => Number(a.sqrt()),
            (Self::Mod, [Number(a), Number(b)]) if *b != 0.0 => Number(a.rem_euclid(*b)),
            (Self::Count, [Numbers(list)]) => Number(list.len() as f64),
            (Self::At, [Numbers(list), Number(index)]) => Number(*list.get(list_index(*index)?)?),
            (Self::SetAt, [Numbers(list), Number(index), Number(value)]) => {
                *budget = budget.checked_sub(list.len())?;
                let mut list = list.clone();
                *list.get_mut(list_index(*index)?)? = *value;
                Numbers(list)
            }
            (Self::Sum, [Numbers(list)]) => {
                *budget = budget.checked_sub(list.len())?;
                Number(list.iter().sum())
            }
            (Self::Factorial, [Number(n)]) if n.fract() == 0.0 && (0.0..=170.0).contains(n) => {
                let n = *n as usize;
                *budget = budget.checked_sub(n)?;
                Number((2..=n).fold(1.0, |product, factor| product * factor as f64))
            }
            (Self::Eq, [a, b]) => Bool(a == b),
            (Self::Less, [Number(a), Number(b)]) => Bool(a < b),
            (Self::Not, [Bool(a)]) => Bool(!a),
            (Self::And, [Bool(a), Bool(b)]) => Bool(*a && *b),
            (Self::Or, [Bool(a), Bool(b)]) => Bool(*a || *b),
            (Self::Fixed | Self::Scientific, [Number(n), Number(d)])
                if d.fract() == 0.0 && (0.0..=9.0).contains(d) =>
            {
                let precision = *d as usize;
                Text(if matches!(self, Self::Fixed) {
                    format!("{n:.precision$}")
                } else {
                    format!("{n:.precision$e}")
                })
            }
            (Self::Concat, [Text(a), Text(b)]) => Text(format!("{a}{b}")),
            (Self::Length, [Text(s)]) => Number(s.chars().count() as f64),
            (Self::AsciiIdentifier, [Text(s)]) => {
                let mut bytes = s.bytes();
                Bool(
                    bytes.next().is_some_and(|c| c.is_ascii_alphabetic())
                        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-'),
                )
            }
            (Self::IsNumber, [Text(s)]) => Bool(parse_number(s).is_some()),
            (Self::ParseNumber, [Text(s)]) => Number(parse_number(s)?),
            (
                Self::TreeInsert | Self::TreeRemove | Self::TreeSearchLength,
                [Tree(tree), Number(value)],
            ) => {
                *budget = budget.checked_sub(tree.slots().len())?;
                match self {
                    Self::TreeInsert => Tree(tree.insert(*value)),
                    Self::TreeRemove => Tree(tree.remove(*value)),
                    _ => Number(tree.search(*value).len() as f64),
                }
            }
            _ => return None,
        };
        Some(value)
    }
}

fn list_index(n: f64) -> Option<usize> {
    (n >= 0.0 && n.fract() == 0.0 && n < usize::MAX as f64).then_some(n as usize)
}

fn parse_number(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}

pub(super) struct TypeContext<'a> {
    pub names: &'a BTreeMap<String, Kind>,
    pub indexed: bool,
    pub loops: usize,
    pub limits: Limits,
}

impl Expr {
    pub(super) fn kind(&self, context: &TypeContext<'_>) -> Result<Kind, &'static str> {
        let mut budget = context.limits.expression_nodes;
        self.check(context, 1, &mut budget)
    }

    fn check(
        &self,
        cx: &TypeContext<'_>,
        depth: usize,
        budget: &mut usize,
    ) -> Result<Kind, &'static str> {
        if *budget == 0 || depth > cx.limits.expression_depth {
            return Err("expression exceeds its size or nesting limit");
        }
        *budget -= 1;
        let mut child = |expr: &Expr| expr.check(cx, depth + 1, budget);
        match self {
            Self::Literal { value } if value.allowed(cx.limits) => Ok(value.kind()),
            Self::Literal { .. } => Err("literal exceeds its value limit"),
            Self::State { name } => cx
                .names
                .get(name)
                .copied()
                .ok_or("unknown state or derived value"),
            Self::Index if cx.indexed => Ok(Kind::Number),
            Self::Index => Err("index requires a chart or repeated component"),
            Self::RangeIndex { outer } if *outer < cx.loops => Ok(Kind::Number),
            Self::RangeIndex { .. } => Err("range index must name an enclosing range"),
            Self::Range { count, value } => {
                if child(count)? != Kind::Number {
                    return Err("range count must be numeric");
                }
                let nested = TypeContext {
                    loops: cx.loops + 1,
                    ..*cx
                };
                if value.check(&nested, depth + 1, budget)? != Kind::Number {
                    return Err("range values must be numeric");
                }
                Ok(Kind::Numbers)
            }
            Self::Filter { values, when } => {
                if child(values)? != Kind::Numbers {
                    return Err("filter requires a numeric list");
                }
                let nested = TypeContext {
                    loops: cx.loops + 1,
                    ..*cx
                };
                if when.check(&nested, depth + 1, budget)? != Kind::Bool {
                    return Err("filter requires a boolean predicate");
                }
                Ok(Kind::Numbers)
            }
            Self::Lookup { index, items } => {
                let Some((first, rest)) = items.split_first() else {
                    return Err("lookup requires a nonempty list");
                };
                if items.len() > cx.limits.collection_items || child(index)? != Kind::Number {
                    return Err("lookup requires a bounded list and a numeric index");
                }
                let kind = child(first)?;
                for item in rest {
                    if child(item)? != kind {
                        return Err("lookup items must share a type");
                    }
                }
                Ok(kind)
            }
            Self::If {
                condition,
                then,
                otherwise,
            } => {
                let condition = child(condition)?;
                let kind = child(then)?;
                if condition != Kind::Bool || kind != child(otherwise)? {
                    return Err("conditional requires a boolean and two values of the same type");
                }
                Ok(kind)
            }
            Self::Call {
                function: Function::Eq,
                args,
            } => match args.as_slice() {
                [a, b] if child(a)? == child(b)? => Ok(Kind::Bool),
                _ => Err("eq requires two values of the same type"),
            },
            Self::Call { function, args } => {
                let (parameters, result) = function.signature();
                if args.len() != parameters.len() {
                    return Err("wrong number of function arguments");
                }
                for (arg, expected) in args.iter().zip(parameters) {
                    if child(arg)? != *expected {
                        return Err("wrong function argument type");
                    }
                }
                Ok(result)
            }
        }
    }

    pub(super) fn evaluate(
        &self,
        values: &BTreeMap<String, Value>,
        index: Option<usize>,
        limits: Limits,
        budget: &mut usize,
    ) -> Option<Value> {
        self.evaluate_in(values, index, &mut Vec::new(), limits, budget)
    }

    fn evaluate_in(
        &self,
        values: &BTreeMap<String, Value>,
        index: Option<usize>,
        loops: &mut Vec<usize>,
        limits: Limits,
        budget: &mut usize,
    ) -> Option<Value> {
        *budget = budget.checked_sub(1)?;
        let mut child = |expr: &Expr| expr.evaluate_in(values, index, loops, limits, budget);
        let result = match self {
            Self::Literal { value } => value.clone(),
            Self::State { name } => values.get(name)?.clone(),
            Self::Index => Value::Number(index? as f64),
            Self::RangeIndex { outer } => Value::Number(*loops.iter().rev().nth(*outer)? as f64),
            Self::Range { count, value } => {
                let count = child(count)?
                    .number()?
                    .clamp(0.0, limits.collection_items as f64)
                    as usize;
                let mut list = Vec::with_capacity(count);
                for at in 0..count {
                    loops.push(at);
                    let next = value.evaluate_in(values, index, loops, limits, budget);
                    loops.pop();
                    list.push(next?.number()?);
                }
                Value::Numbers(list)
            }
            Self::Filter { values: list, when } => {
                let Value::Numbers(input) = child(list)? else {
                    return None;
                };
                let mut kept = Vec::with_capacity(input.len());
                for (at, value) in input.into_iter().enumerate() {
                    loops.push(at);
                    let result = when.evaluate_in(values, index, loops, limits, budget);
                    loops.pop();
                    match result? {
                        Value::Bool(true) => kept.push(value),
                        Value::Bool(false) => {}
                        _ => return None,
                    }
                }
                Value::Numbers(kept)
            }
            Self::Lookup { index, items } => {
                let at = child(index)?.number()?;
                if at < 0.0 || at.fract() != 0.0 {
                    return None;
                }
                child(items.get(at as usize)?)?
            }
            Self::If {
                condition,
                then,
                otherwise,
            } => match child(condition)? {
                Value::Bool(true) => child(then)?,
                Value::Bool(false) => child(otherwise)?,
                _ => return None,
            },
            Self::Call { function, args } => match args.as_slice() {
                [a] => {
                    let a = child(a)?;
                    function.apply(&[a], budget)?
                }
                [a, b] => {
                    let a = child(a)?;
                    let b = child(b)?;
                    function.apply(&[a, b], budget)?
                }
                [a, b, c] => {
                    let a = child(a)?;
                    let b = child(b)?;
                    let c = child(c)?;
                    function.apply(&[a, b, c], budget)?
                }
                _ => return None,
            },
        };
        result.allowed(limits).then_some(result)
    }
}
