use rune_parts::live::{Effect, Event, Expr, Limits, Node, State, Surface, Value, fence_matches};
use rune_parts::{Block, parse_note};
use serde_json::{Value as Json, json};
use std::{fs, path::Path};

const EXAMPLES: &str = "../opencode-rune/docs/intelligent-ui/examples";

fn parse(source: &str) -> Result<Surface, rune_parts::live::Error> {
    Surface::parse(source, Limits::CHAT)
}

fn fixture(name: &str) -> Surface {
    let markdown = fs::read_to_string(Path::new(EXAMPLES).join(format!("{name}.md"))).unwrap();
    let [
        Block::Fence {
            body, open: false, ..
        },
    ] = &parse_note(&markdown, false)
        .into_iter()
        .filter(|block| matches!(block, Block::Fence { lang, .. } if lang == "ui-live"))
        .collect::<Vec<_>>()[..]
    else {
        panic!("expected one complete surface in {name}")
    };
    parse(body).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn field(surface: &Surface, state: &State, id: &str) -> Value {
    surface.frame(state).get(id).unwrap().clone()
}

fn literal(value: Json) -> Json {
    json!({"op": "literal", "value": value})
}

fn document(root: Json) -> Json {
    json!({"version": 1, "root": root})
}

fn press(surface: &Surface, state: &mut State, id: &str) -> Effect {
    surface.dispatch(state, id, None, Event::Press)
}

#[test]
fn linked_list_selection_and_optional_pointer_are_independent() {
    let surface = fixture("phase-ii/linked-lists");
    let Node::Section { children, .. } = surface.root() else {
        panic!("expected the fixture's section");
    };
    let Node::Graph { edges, .. } = &children[1] else {
        panic!("expected the pointer diagram");
    };
    let shortcut = edges
        .iter()
        .find(|edge| edge.from == "a" && edge.to == "x")
        .and_then(|edge| edge.when.as_ref())
        .expect("optional skip pointer");
    let mut state = surface.initial();
    assert_eq!(
        surface.frame(&state).evaluate(shortcut, None),
        Some(Value::Bool(false))
    );
    assert_eq!(
        surface.dispatch(&mut state, "shortcut", None, Event::Toggle),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(&mut state, "nodes", None, Event::SelectVertex(3)),
        Effect::Changed
    );
    assert_eq!(field(&surface, &state, "selected"), Value::Text("x".into()));
    assert_eq!(
        surface.frame(&state).evaluate(shortcut, None),
        Some(Value::Bool(true))
    );
}

#[test]
fn saved_round_robin_trace_matches_independent_schedule() {
    let surface = fixture("phase-ii/scheduler");
    let Node::Section { children, .. } = surface.root() else {
        panic!("expected the fixture's section");
    };
    let Node::Plot { series, .. } = &children[1] else {
        panic!("expected the remaining-work plot");
    };
    let mut state = surface.initial();
    let mut work = [5_u32, 3, 2];
    let mut queue = std::collections::VecDeque::from([0, 1, 2]);
    loop {
        let mut frame = surface.frame(&state);
        for (job, ticks) in work.iter().enumerate() {
            assert_eq!(
                frame.evaluate(&series[0].value, Some(job)),
                Some(Value::Number(f64::from(*ticks)))
            );
        }
        let Some(job) = queue.pop_front() else { break };
        assert_eq!(press(&surface, &mut state, "next"), Effect::Changed);
        work[job] = work[job].saturating_sub(2);
        if work[job] > 0 {
            queue.push_back(job);
        }
    }
    assert_eq!(press(&surface, &mut state, "next"), Effect::None);
}

#[test]
fn compound_interest_matches_yearly_accumulation_after_each_edit() {
    let surface = fixture("phase-ii/interest");
    let Node::Section { children, .. } = surface.root() else {
        panic!("expected the fixture's section");
    };
    let Node::Text { value, .. } = &children[1] else {
        panic!("expected the balance readout");
    };
    let mut state = surface.initial();
    for (control, input) in [
        ("amount", 2300.0),
        ("deposit", 450.0),
        ("apr", 0.0),
        ("horizon", 20.0),
        ("apr", 6.25),
    ] {
        assert_eq!(
            surface.dispatch(&mut state, control, None, Event::Slide(input)),
            Effect::Changed
        );
        let mut frame = surface.frame(&state);
        let principal = frame.get("principal").unwrap().number().unwrap();
        let contribution = frame.get("annual").unwrap().number().unwrap();
        let rate = frame.get("rate").unwrap().number().unwrap() / 100.0;
        let years = frame.get("years").unwrap().number().unwrap() as u32;
        let expected = (0..years).fold(principal, |balance, _| {
            balance * (1.0 + rate) + contribution
        });
        assert_eq!(
            frame.evaluate(value, None),
            Some(Value::Text(format!(
                "Projected ending balance  ${expected:.2}"
            )))
        );
    }
}

#[test]
fn both_phases_parse_and_compute_initial_frames() {
    for name in [
        "poisson",
        "tree",
        "config",
        "architecture",
        "sorting",
        "phase-ii/poisson",
        "phase-ii/binomial",
        "phase-ii/linked-lists",
        "phase-ii/matrix",
        "phase-ii/scheduler",
        "phase-ii/interest",
        "phase-ii/traversal",
        "phase-ii/state-machine",
    ] {
        let surface = fixture(name);
        assert!(
            surface
                .frame(&surface.initial())
                .visible(surface.root(), None),
            "{name}"
        );
    }
}

#[test]
fn malformed_fields_versions_and_capabilities_are_rejected() {
    for root in [
        json!({"component": "browser", "id": "x"}),
        json!({"component": "button", "id": "x", "label": "X", "action": {"action": "shell"}}),
        json!({"component": "text", "id": "x", "value": literal(json!("X")), "href": "file:///tmp/x"}),
        json!({"component": "text", "id": "x", "value": {"op": "state", "name": "missing"}}),
        json!({"component": "row", "id": "x", "children": [{"component": "divider", "id": "x"}]}),
    ] {
        assert!(parse(&document(root).to_string()).is_err());
    }
    assert!(parse(r#"{"version":3,"root":{"component":"divider","id":"x"}}"#).is_err());
}

#[test]
fn structural_and_payload_limits_are_enforced() {
    let oversized = " ".repeat(Limits::CHAT.source_bytes + 1);
    assert!(parse(&oversized).unwrap_err().message.contains("payload"));
    let deep = format!("{}0{}", "[".repeat(65), "]".repeat(65));
    assert!(parse(&deep).unwrap_err().message.contains("nesting"));
    let text = document(json!({"component":"text","id":"x",
        "value":literal(json!("a".repeat(Limits::CHAT.text_bytes + 1)))}));
    assert!(parse(&text.to_string()).is_err());
    let nodes: Vec<_> = (0..Limits::CHAT.nodes)
        .map(|i| json!({"component":"divider", "id":format!("node-{i}")}))
        .collect();
    assert!(
        parse(&document(json!({"component":"column","id":"root","children":nodes})).to_string())
            .is_err()
    );
}

#[test]
fn bounded_mutations_and_prefixes_do_not_panic() {
    let source =
        document(json!({"component":"text","id":"x","value":literal(json!("sample"))})).to_string();
    for offset in 0..source.len() {
        assert!(parse(&source[..offset]).is_err());
    }
    for seed in 0..256usize {
        let mut mutated = source.as_bytes().to_vec();
        let index = (seed * 31 + 7) % mutated.len();
        mutated[index] = b"{}[]0123\\ \"a"[(seed * 13) % 12];
        let _ = parse(std::str::from_utf8(&mutated).unwrap());
    }
}

#[test]
fn exact_closed_source_controls_fence_authority() {
    let body = "{\"version\":1}\n";
    let complete = format!("Intro\n\n```ui-live\n{body}```\n");
    assert!(fence_matches(&complete, 3, body));
    assert!(!fence_matches(&complete, 2, body));
    assert!(!fence_matches(&complete, 3, "{}\n"));
    assert!(!fence_matches(
        &format!("Intro\n\n```ui-live\n{body}"),
        3,
        body
    ));
    assert!(!fence_matches(
        &format!("````text\n\n```ui-live\n{body}```\n````\n"),
        3,
        body
    ));
    let split = parse_note(&complete, true);
    assert!(matches!(
        &split[..],
        [Block::Prose { .. }, Block::Fence { open: false, .. }]
    ));
}

#[test]
fn poisson_recomputes_and_resets_with_isolated_state() {
    let surface = fixture("poisson");
    let mut active = surface.initial();
    let untouched = surface.initial();
    let initial = field(&surface, &active, "probability").number().unwrap();
    assert!((initial - 0.195_366_814_813_164_56).abs() < 1e-12);
    assert_eq!(
        surface.dispatch(&mut active, "rate", None, Event::Slide(f64::NAN)),
        Effect::None
    );
    assert_eq!(
        surface.dispatch(&mut active, "rate", None, Event::Slide(0.0)),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(&mut active, "events", None, Event::Slide(0.0)),
        Effect::Changed
    );
    assert_eq!(field(&surface, &active, "probability"), Value::Number(1.0));
    assert_eq!(
        field(&surface, &untouched, "probability"),
        Value::Number(initial)
    );
    assert_eq!(press(&surface, &mut active, "reset"), Effect::Changed);
    assert_eq!(active, untouched);
}

#[test]
fn configuration_copy_requires_valid_input_and_explicit_press() {
    let surface = fixture("config");
    let mut state = surface.initial();
    assert_eq!(press(&surface, &mut state, "copy"), Effect::None);
    assert_eq!(
        surface.dispatch(&mut state, "name", None, Event::Edit("server".into())),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(&mut state, "environment", None, Event::Choose(99)),
        Effect::None
    );
    assert_eq!(
        surface.dispatch(&mut state, "environment", None, Event::Choose(1)),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(&mut state, "debug", None, Event::Toggle),
        Effect::Changed
    );
    let value = "SERVICE_NAME=server\nENVIRONMENT=staging\nDEBUG=1";
    assert_eq!(
        press(&surface, &mut state, "copy"),
        Effect::Copy(value.into())
    );
    assert_eq!(
        field(&surface, &state, "preview"),
        Value::Text(value.into())
    );
}

#[test]
fn tree_inserts_searches_and_deletes_by_path() {
    let surface = fixture("tree");
    let mut state = surface.initial();
    assert_eq!(
        surface.dispatch(&mut state, "value", None, Event::Edit("9".into())),
        Effect::Changed
    );
    assert_eq!(press(&surface, &mut state, "insert"), Effect::Changed);
    let Value::Tree(tree) = field(&surface, &state, "tree") else {
        panic!("expected tree")
    };
    assert_eq!(tree.search(9.0), vec![0, 2, 5, 11]);
    assert_eq!(tree.slots()[11], Some(9.0));
    assert_eq!(press(&surface, &mut state, "delete"), Effect::Changed);
    let Value::Tree(tree) = field(&surface, &state, "tree") else {
        panic!("expected tree")
    };
    assert_eq!(tree.search(9.0), vec![0, 2, 5]);
}

#[test]
fn graph_rejects_hidden_targets_and_drafts_without_submission() {
    let surface = fixture("architecture");
    let mut state = surface.initial();
    let NodeGraph { part_index } = NodeGraph::new(&surface);
    assert_eq!(
        surface.dispatch(
            &mut state,
            "dependencies",
            None,
            Event::SelectVertex(part_index)
        ),
        Effect::None
    );
    assert_eq!(
        surface.dispatch(&mut state, "expand", None, Event::Toggle),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(
            &mut state,
            "dependencies",
            None,
            Event::SelectVertex(part_index)
        ),
        Effect::Changed
    );
    assert!(
        matches!(press(&surface, &mut state, "explain"), Effect::DraftFollowUp(text) if !text.is_empty())
    );
}

struct NodeGraph {
    part_index: usize,
}

impl NodeGraph {
    fn new(surface: &Surface) -> Self {
        use rune_parts::live::Node;
        let Node::Section { children, .. } = surface.root() else {
            panic!("expected section")
        };
        let nodes = children
            .iter()
            .find_map(|child| match child {
                Node::Graph { nodes, .. } => Some(nodes),
                _ => None,
            })
            .unwrap();
        Self {
            part_index: nodes.iter().position(|node| node.id == "parts").unwrap(),
        }
    }
}

#[test]
fn sorting_progress_is_local_and_reversible() {
    let surface = fixture("sorting");
    let mut state = surface.initial();
    for _ in 0..2 {
        assert_eq!(press(&surface, &mut state, "forward"), Effect::Changed);
    }
    assert_eq!(field(&surface, &state, "step"), Value::Number(2.0));
    assert_eq!(press(&surface, &mut state, "previous"), Effect::Changed);
    assert_eq!(field(&surface, &state, "step"), Value::Number(1.0));
    assert_eq!(press(&surface, &mut state, "reset"), Effect::Changed);
    assert_eq!(state, surface.initial());
}

#[test]
fn matrix_product_changes_when_input_is_edited() {
    let surface = fixture("phase-ii/matrix");
    let mut state = surface.initial();
    assert_eq!(
        field(&surface, &state, "product"),
        Value::Numbers(vec![19., 22., 43., 50.])
    );
    assert_eq!(
        surface.dispatch(&mut state, "edit-a0", None, Event::Edit("2".into())),
        Effect::Changed
    );
    assert_eq!(
        field(&surface, &state, "product"),
        Value::Numbers(vec![24., 28., 43., 50.])
    );
}

#[test]
fn state_machine_rejects_transitions_when_controls_are_hidden() {
    let surface = fixture("phase-ii/state-machine");
    let mut state = surface.initial();
    assert_eq!(press(&surface, &mut state, "stop"), Effect::None);
    assert_eq!(press(&surface, &mut state, "start"), Effect::Changed);
    assert_eq!(press(&surface, &mut state, "fault"), Effect::Changed);
    assert_eq!(press(&surface, &mut state, "start"), Effect::None);
    assert_eq!(press(&surface, &mut state, "stop"), Effect::None);
    assert_eq!(field(&surface, &state, "mode"), Value::Text("Fault".into()));
    assert_eq!(press(&surface, &mut state, "clear"), Effect::Changed);
    assert_eq!(state, surface.initial());
}

#[test]
fn expression_budget_and_arithmetic_failures_remain_value_local() {
    let source = r#"{"version":1,"root":{"component":"divider","id":"root"}}"#;
    let surface = Surface::parse(
        source,
        Limits {
            evaluation_steps: 10,
            ..Limits::CHAT
        },
    )
    .unwrap();
    let parse_expr = |value| serde_json::from_value::<Expr>(value).unwrap();
    let div = json!({"op":"call","function":"div","args":[literal(json!(1)),literal(json!(0))]});
    let safe = parse_expr(
        json!({"op":"if","condition":literal(json!(true)),"then":literal(json!(42)),"otherwise":div}),
    );
    let mut frame = surface.frame(&surface.initial());
    assert_eq!(frame.evaluate(&parse_expr(div), None), None);
    assert_eq!(frame.evaluate(&safe, None), Some(Value::Number(42.0)));
    let next = parse_expr(literal(json!(1)));
    for _ in 0..10 {
        let _ = frame.evaluate(&next, None);
    }
    assert_eq!(frame.evaluate(&next, None), None);
}

#[test]
fn exported_schema_and_prompt_hint_are_available() {
    let schema = serde_json::to_value(rune_parts::live::json_schema()).unwrap();
    assert!(schema["properties"]["root"].is_object());
    assert!(schema["$defs"]["Expr"].is_object());
    let prompt = rune_parts::live::with_generation_hint("Show a distribution");
    assert!(prompt.contains("Prefer ordinary Markdown"));
    assert!(prompt.ends_with("</rune-capability>\n\nShow a distribution"));
}

#[test]
fn repeated_controls_recheck_bounds_after_collection_shrinks() {
    let wire = json!({
        "version": 1,
        "state": [{"id": "count", "initial": 2}, {"id": "selected", "initial": 0}],
        "root": {"component": "column", "id": "root", "children": [
            {"component": "slider", "id": "count-slider", "label": "Items", "state": "count", "min": 0, "max": 2, "step": 1},
            {"component": "repeat", "id": "items", "count": {"op": "state", "name": "count"}, "child": {
                "component": "button", "id": "pick", "label": "Pick",
                "action": {"action": "set", "state": "selected", "value": {"op": "index"}}
            }}
        ]}
    });
    let surface = parse(&wire.to_string()).unwrap();
    let mut state = surface.initial();
    assert_eq!(
        surface.dispatch(&mut state, "pick", Some(1), Event::Press),
        Effect::Changed
    );
    assert_eq!(field(&surface, &state, "selected"), Value::Number(1.0));
    assert_eq!(
        surface.dispatch(&mut state, "count-slider", None, Event::Slide(0.0)),
        Effect::Changed
    );
    assert_eq!(
        surface.dispatch(&mut state, "pick", Some(1), Event::Press),
        Effect::None
    );
    assert_eq!(
        surface.dispatch(&mut state, "pick", None, Event::Press),
        Effect::None
    );
}

#[test]
fn poisson_plot_switches_between_reactive_pmf_and_cdf() {
    use rune_parts::live::Node;
    let surface = fixture("phase-ii/poisson");
    let mut state = surface.initial();
    let Node::Section { children, .. } = surface.root() else {
        panic!("expected section")
    };
    let plots: Vec<_> = children
        .iter()
        .filter_map(|node| match node {
            Node::Plot { series, .. } => Some((node, &series[0].value)),
            _ => None,
        })
        .collect();
    let [(pmf, probability), (cdf, cumulative)] = plots[..] else {
        panic!("expected two plots")
    };
    let mut frame = surface.frame(&state);
    assert!(frame.visible(pmf, None));
    assert!(!frame.visible(cdf, None));
    let mass = frame
        .evaluate(probability, Some(3))
        .unwrap()
        .number()
        .unwrap();
    assert!((mass - 0.195_366_814_813_164_56).abs() < 1e-12);
    assert_eq!(
        surface.dispatch(&mut state, "mode", None, Event::Choose(1)),
        Effect::Changed
    );
    let mut frame = surface.frame(&state);
    assert!(frame.visible(cdf, None));
    assert!(!frame.visible(pmf, None));
    let total = frame
        .evaluate(cumulative, Some(3))
        .unwrap()
        .number()
        .unwrap();
    assert!((total - 0.433_470_120_366_708_96).abs() < 1e-12);
}
