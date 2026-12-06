use rune_parts::live::{Effect, Event, Limits, Surface, Value};
use serde_json::{Value as Json, json};

fn document(predicate: Json) -> Json {
    json!({
        "version": 2,
        "state": [{"id": "threshold", "initial": 2}],
        "derived": [
            {"id": "input", "value": {"op": "literal", "value": [5, 2, 3, 2, 1, 4]}},
            {"id": "selected", "value": {
                "op": "filter", "values": {"op": "state", "name": "input"}, "when": predicate
            }},
            {"id": "total", "value": {
                "op": "call", "function": "sum", "args": [{"op": "state", "name": "selected"}]
            }}
        ],
        "root": {"component": "slider", "id": "threshold-control", "label": "Minimum",
                 "state": "threshold", "min": 0, "max": 6, "step": 1}
    })
}

fn predicate() -> Json {
    json!({
        "op": "call", "function": "not", "args": [{
            "op": "call", "function": "less", "args": [
                {"op": "call", "function": "at", "args": [
                    {"op": "state", "name": "input"}, {"op": "range_index"}
                ]},
                {"op": "state", "name": "threshold"}
            ]
        }]
    })
}

#[test]
fn filtered_list_is_stable_and_reacts_to_every_slider_value() {
    let surface = Surface::parse(&document(predicate()).to_string(), Limits::CHAT).unwrap();
    let mut state = surface.initial();
    for threshold in [0.0, 2.0, 6.0, 3.0, 1.0, 4.0, 5.0] {
        assert_eq!(
            surface.dispatch(
                &mut state,
                "threshold-control",
                None,
                Event::Slide(threshold)
            ),
            Effect::Changed
        );
        let expected: Vec<_> = [5.0, 2.0, 3.0, 2.0, 1.0, 4.0]
            .into_iter()
            .filter(|&value| value >= threshold)
            .collect();
        let frame = surface.frame(&state);
        assert_eq!(
            frame.get("total"),
            Some(&Value::Number(expected.iter().sum()))
        );
        assert_eq!(frame.get("selected"), Some(&Value::Numbers(expected)));
    }
}

#[test]
fn filter_requires_boolean_predicates_and_shares_the_step_budget() {
    let invalid = document(json!({"op": "range_index"}));
    assert!(
        Surface::parse(&invalid.to_string(), Limits::CHAT)
            .unwrap_err()
            .message
            .contains("boolean predicate")
    );
    let limits = Limits {
        evaluation_steps: 8,
        ..Limits::CHAT
    };
    let surface = Surface::parse(&document(predicate()).to_string(), limits).unwrap();
    let state = surface.initial();
    let frame = surface.frame(&state);
    assert_eq!(frame.get("selected"), None);
    assert_eq!(frame.get("total"), None);
}
