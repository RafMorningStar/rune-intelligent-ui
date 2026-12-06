use rune_parts::live::{
    Address, Effect, Event, Limits, Rejection, Revisions, Surface, ValidationStage, Value,
};
use serde_json::json;
use std::rc::Rc;

fn minted(n: u32) -> Address {
    Address {
        surface: format!("{n:032x}"),
        revision: format!("{:032x}", n + 100),
    }
}

fn document(initial: f64, max: f64, replace: Option<serde_json::Value>) -> Rc<Surface> {
    let mut doc = json!({
        "version": 2,
        "state": [{"id":"x","initial":initial},{"id":"secret","initial":""},{"id":"on","initial":false}],
        "root": {"component":"column","id":"root","children":[
            {"component":"slider","id":"slider","label":"Set X","state":"x","min":0,"max":max,"step":1},
            {"component":"input","id":"input","label":"Private","state":"secret"},
            {"component":"toggle","id":"toggle","label":"On","state":"on"}
        ]}
    });
    if let Some(replace) = replace {
        doc["replace"] = replace;
    }
    Rc::new(Surface::parse(&doc.to_string(), Limits::CHAT).unwrap())
}

fn replacement(address: &Address, from: &str, to: &str) -> serde_json::Value {
    json!({"surface":address.surface,"revision":address.revision,"migrate":[{"from":from,"to":to}]})
}

#[test]
fn revision_preserves_state_and_invalidates_old_callbacks_by_position() {
    let mut history = Revisions::default();
    let first = document(2.0, 10.0, None);
    let mut edited = first.initial();
    assert_eq!(
        first.dispatch(&mut edited, "slider", None, Event::Slide(7.0)),
        Effect::Changed
    );
    let address = minted(1);
    let a = history.accept("first", address.clone(), first).unwrap();
    let b = history
        .accept(
            "second",
            minted(2),
            document(3.0, 12.0, Some(replacement(&address, "x", "x"))),
        )
        .unwrap();
    assert!(!history.is_current(a));
    assert!(history.is_current(b));
    let state = history
        .state(b, |old| (old.location == "first").then(|| edited.clone()))
        .unwrap();
    assert_eq!(
        history.get(b).unwrap().plan.frame(&state).get("x"),
        Some(&Value::Number(7.0))
    );
    assert_eq!(
        history.accept(
            "late",
            minted(3),
            document(3.0, 10.0, Some(replacement(&address, "x", "x")))
        ),
        Err(Rejection::Stale)
    );
    let mut other_session = Revisions::default();
    assert_eq!(
        other_session.accept(
            "foreign",
            minted(3),
            document(3.0, 10.0, Some(replacement(&address, "x", "x")))
        ),
        Err(Rejection::Stale)
    );
    assert!(history.is_current(b));
}

#[test]
fn revision_rejects_missing_or_wrong_types_and_defaults_changed_domains() {
    let mut history = Revisions::default();
    let address = minted(1);
    let first = document(2.0, 10.0, None);
    let mut edited = first.initial();
    first.dispatch(&mut edited, "slider", None, Event::Slide(9.0));
    let a = history.accept(1, address.clone(), first).unwrap();
    for (from, to) in [("gone", "x"), ("secret", "x")] {
        assert_eq!(
            history.accept(
                2,
                minted(2),
                document(3.0, 5.0, Some(replacement(&address, from, to)))
            ),
            Err(Rejection::Migration)
        );
        assert!(history.is_current(a));
    }
    let b = history
        .accept(
            2,
            minted(2),
            document(3.0, 5.0, Some(replacement(&address, "x", "x"))),
        )
        .unwrap();
    let state = history
        .state(b, |old| (old.location == 1).then(|| edited.clone()))
        .unwrap();
    assert_eq!(
        history.get(b).unwrap().plan.frame(&state).get("x"),
        Some(&Value::Number(3.0))
    );
}

#[test]
fn saved_settings_drop_text_and_revalidate_corrupt_or_incompatible_values() {
    let plan = document(2.0, 10.0, None);
    let mut state = plan.initial();
    plan.dispatch(&mut state, "input", None, Event::Edit("sensitive".into()));
    plan.dispatch(&mut state, "slider", None, Event::Slide(6.0));
    plan.dispatch(&mut state, "toggle", None, Event::Toggle);
    let saved = plan.saved_settings(&state);
    assert_eq!(saved, json!({"x":6.0,"on":true}));
    let mut restored = plan.initial();
    plan.restore_settings(&mut restored, &saved);
    assert_eq!(plan.frame(&restored).get("x"), Some(&Value::Number(6.0)));
    assert_eq!(plan.frame(&restored).get("on"), Some(&Value::Bool(true)));
    assert_eq!(
        plan.frame(&restored).get("secret"),
        Some(&Value::Text(String::new()))
    );
    plan.restore_settings(
        &mut restored,
        &json!({"x":99,"on":"true","secret":"blocked","foreign":1}),
    );
    assert_eq!(plan.saved_settings(&restored), saved);
    plan.restore_settings(&mut restored, &json!([false]));
    assert_eq!(plan.saved_settings(&restored), saved);
}

#[test]
fn diagnostics_distinguish_shape_semantics_and_resources() {
    for (wire, stage) in [
        ("{".to_owned(), ValidationStage::Structure),
        (
            r#"{"version":99,"root":{"component":"divider","id":"root"}}"#.to_owned(),
            ValidationStage::Semantics,
        ),
        (
            " ".repeat(Limits::CHAT.source_bytes + 1),
            ValidationStage::Resource,
        ),
    ] {
        assert_eq!(
            Surface::parse(&wire, Limits::CHAT).unwrap_err().stage,
            stage
        );
    }
}
