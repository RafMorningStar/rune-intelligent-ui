//! Adapts the visible transcript to the portable revision index.

use std::cell::RefCell;
use std::rc::Rc;

use opencode_kit::model::{Message, Part};
use rune_parts::{Block, live::{Address, Revisions}, parse_note};
use sha2::{Digest, Sha256};

use super::{MAX_PER_SECTION, Store};
use crate::TimelineHost;

const MAX_MESSAGES: usize = 2048;
const MAX_BYTES: usize = 2 * 1024 * 1024;
const MAX_SURFACES: usize = 64;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Location {
    row: String,
    line: usize,
    digest: [u8; 32],
}

impl Location {
    pub(super) fn new(row: &str, line: usize, source: &str) -> Self {
        Self { row: row.to_owned(), line, digest: Sha256::digest(source).into() }
    }

    fn mint(&self, origin: &str, session: &str) -> Address {
        let mut hash = Sha256::new();
        for field in [origin, session, &self.row] {
            hash.update((field.len() as u64).to_be_bytes());
            hash.update(field.as_bytes());
        }
        hash.update((self.line as u64).to_be_bytes());
        hash.update(self.digest);
        let mut revision = hash.clone();
        hash.update(b"surface");
        revision.update(b"revision");
        Address { surface: short_hex(hash.finalize()), revision: short_hex(revision.finalize()) }
    }
}

fn short_hex(hash: impl AsRef<[u8]>) -> String {
    hash.as_ref()[..16].iter().map(|byte| format!("{byte:02x}")).collect()
}

#[derive(PartialEq, Eq)]
struct Stamp {
    origin: String,
    session: String,
    version: u64,
    revert: Option<String>,
}

type Index = Rc<Revisions<Location>>;

#[derive(Default)]
pub(super) struct IndexCache(RefCell<Option<(Stamp, Option<Index>)>>);

impl Store {
    pub(super) fn revisions<S: TimelineHost>(&self, host: &S, session: &str) -> Option<Index> {
        let origin = host.live_ui_origin();
        let revert = host.session_revert(session);
        let stamp = host.transcript_version(session).map(|version| Stamp {
            origin: origin.to_owned(), session: session.to_owned(), version,
            revert: revert.map(str::to_owned),
        });
        if let Some(stamp) = &stamp
            && let Some((cached, index)) = self.revisions.0.borrow().as_ref()
            && cached == stamp
        {
            return index.clone();
        }
        let index = host.with_transcript(session, |transcript| {
            let messages = &transcript.messages[..transcript.visible_len(revert)];
            if messages.len() > MAX_MESSAGES {
                return None;
            }
            let mut revisions = Revisions::default();
            let mut bytes = 0;
            let mut surfaces = 0;
            for message in messages {
                let Message::Assistant(assistant) = message else { continue };
                if assistant.completed.is_none() || assistant.error.is_some() {
                    continue;
                }
                let text_parts = assistant.parts.iter().filter_map(|part| match part {
                    Part::Text { text } => Some(text),
                    _ => None,
                });
                for (ordinal, text) in text_parts.enumerate() {
                    bytes += text.len();
                    if bytes > MAX_BYTES {
                        return None;
                    }
                    if !text.contains(rune_parts::live::LANG) {
                        continue;
                    }
                    for (line, source, open) in parse_note(text, false).into_iter().filter_map(|block| match block {
                        Block::Fence { line, lang, body, open } if lang == rune_parts::live::LANG => Some((line, body, open)),
                        _ => None,
                    }).take(MAX_PER_SECTION) {
                        if open {
                            continue;
                        }
                        surfaces += 1;
                        if surfaces > MAX_SURFACES {
                            return None;
                        }
                        if let Ok(plan) = self.plan(&source).1 && plan.revisable() {
                            let location = Location::new(&format!("t-{}-{ordinal}", assistant.id), line, &source);
                            let minted = location.mint(origin, session);
                            let _ = revisions.accept(location, minted, plan);
                        }
                    }
                }
            }
            Some(Rc::new(revisions))
        }).flatten();
        if let Some(stamp) = stamp {
            *self.revisions.0.borrow_mut() = Some((stamp, index.clone()));
        }
        index
    }

    /// Compact app-owned context. Neither assistant labels nor local control values enter prompts.
    pub fn revision_context<S: TimelineHost>(&self, host: &S) -> String {
        let Some(session) = host.active_session_id() else { return String::new() };
        let Some(index) = self.revisions(host, session) else { return String::new() };
        let mut lines = index.newest().take(2).map(|entry| format!(
            "surface={} revision={} writable={}",
            entry.address.surface,
            entry.address.revision,
            entry.plan.state_fields().take(8).collect::<Vec<_>>().join(","),
        )).peekable();
        if lines.peek().is_none() {
            return String::new();
        }
        format!(
            "<rune-revisions>\nUse these references only when this request revises a surface. See LIVE.md.\n{}\n</rune-revisions>\n\n",
            lines.collect::<Vec<_>>().join("\n"),
        )
    }
}
