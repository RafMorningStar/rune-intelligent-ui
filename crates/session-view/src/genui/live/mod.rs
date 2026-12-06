//! Native interactive surfaces inside assistant Markdown rows.

mod graph;
mod plot;
mod revision;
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
    if open {
        return status(p, if streaming {
            "Preparing interactive UI…"
        } else {
            "Interactive UI was interrupted before it finished."
        });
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
    let (address, inherited) = if surface.revisable() {
        let Some(store) = store else {
            return status(p, "Revisable surfaces require a conversation host.");
        };
        let Some(index) = store.revisions(s, &key.session) else {
            return status(p, "Surface revisions are unavailable for this conversation.");
        };
        let location = revision::Location::new(row, line, &source);
        let Some(slot) = index.position(&location) else {
            return status(p, if streaming {
                "Waiting for this interactive reply to finish…"
            } else {
                "Interactive UI revision was rejected. You can ask for a new surface."
            });
        };
        if !index.is_current(slot) {
            return status(p, "An updated interactive surface appears later in this conversation.");
        }
        let address = index.get(slot).map(|entry| entry.address.clone());
        let inherited = index.state(slot, |entry| {
            store.edited_revision(&key, entry).or_else(|| {
                let saved = s.live_ui_saved(&entry.address.surface, Some(&entry.address.revision))?;
                let mut state = entry.plan.initial();
                entry.plan.restore_settings(&mut state, &saved);
                Some(state)
            })
        }).map(Rc::new);
        (address, inherited)
    } else {
        (None, None)
    };
    let binding = Binding {
        key: Rc::new(key),
        source,
        surface,
        address,
        inherited,
    };
    let state = store.map_or_else(|| binding.surface.initial(), |store| store.state(&binding));
    let enabled = store.is_some() && binding.current(s);
    let revision = store.map_or(0, |store| store.revision(&binding));
    let draft = enabled && s.live_ui_can_draft();
    let save = enabled && s.live_ui_can_save() && binding.address.is_some();
    let saved = save && binding.address.as_ref().is_some_and(|address| s.live_ui_saved(&address.surface, None).is_some());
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
        (draft, save, saved, s.live_ui_storage_revision()),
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
    let draw = || view::draw::<S>(store, p, &binding, &state, width, enabled, draft, save.then_some(saved), &copied);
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
