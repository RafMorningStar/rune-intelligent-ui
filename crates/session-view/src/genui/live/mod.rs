//! Native interactive surfaces inside assistant Markdown rows.

mod graph;
mod plot;
mod store;
mod tree;
mod view;

use std::rc::Rc;

use rune::{El, col, text};
use rune_parts::live::{Limits, Surface};

use crate::{TimelineHost, palette::Pal};

pub use store::Store;
use store::{Binding, Key};

pub(super) const MAX_PER_SECTION: usize = 6;

pub(super) fn status(p: &Pal, label: &str) -> El {
    col().w_full().child(
        text(label)
            .font(crate::style::UI_SMALL)
            .color(p.muted)
            .wrap(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn surface<S: TimelineHost>(
    s: &S,
    p: &Pal,
    row: &str,
    section: &str,
    line: usize,
    source: &str,
    open: bool,
    streaming: bool,
    width: f32,
) -> El {
    if source.len() > Limits::CHAT.source_bytes {
        return status(p, "Interactive UI exceeds the size limit.");
    }
    if open && !streaming {
        return status(p, "Interactive UI was interrupted before it finished.");
    }
    if open && !source.trim_end().ends_with('}') {
        return status(p, "Preparing interactive UI…");
    }
    let store = s.live_ui();
    let (source, plan) = match store {
        Some(store) => store.plan(source),
        None => (
            Rc::from(source),
            Surface::parse(source, Limits::CHAT)
                .map(Rc::new)
                .map_err(Rc::new),
        ),
    };
    let surface = match plan {
        Ok(surface) => surface,
        Err(_) if open => return status(p, "Preparing interactive UI…"),
        Err(_) => {
            return status(
                p,
                "Interactive UI could not be displayed. Ask the agent to regenerate it or explain it in text.",
            );
        }
    };
    let key = Key {
        origin: s.live_ui_origin().to_owned(),
        session: s.active_session_id().unwrap_or_default().to_owned(),
        row: row.to_owned(),
        section: section.to_owned(),
        line,
    };
    let binding = Binding {
        key: Rc::new(key),
        source,
        surface,
    };
    let state = store.map_or_else(|| binding.surface.initial(), |store| store.state(&binding));
    let enabled = !open && store.is_some() && binding.current(s);
    let revision = store.map_or(0, |store| store.revision(&binding));
    let draft = enabled && s.live_ui_can_draft();
    let copy_scope = binding.key.copy_scope();
    let copied: Vec<_> = crate::copied::current(s)
        .into_iter()
        .filter(|key| key.starts_with(&copy_scope))
        .collect();
    let version = (
        binding.source.as_ref(),
        binding.key.origin.as_str(),
        revision,
        width.to_bits(),
        enabled,
        draft,
        &copied,
        rune_kit::math::version(row),
        p.theme,
        p.generation,
        p.dark,
    );
    let id = format!("{section}-interactive-{line}");
    let stamp = std::hash::BuildHasher::hash_one(
        &std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::new(),
        version,
    );
    let draw = || view::draw::<S>(store, p, &binding, &state, width, enabled, draft, &copied);
    // The enclosing timeline row collects pending equations each time it builds. A nested memo
    // hit would skip that collection and the row could miss the worker's completion.
    let native = if binding.source.contains("\"math\"") {
        draw().key(id.clone())
    } else {
        rune::memo(id.clone(), version, || draw().key(id.clone()))
    };
    s.code_block(
        p,
        rune_parts::live::LANG,
        &id,
        &binding.source,
        open,
        stamp,
        native.clone(),
    )
    .unwrap_or(native)
}
