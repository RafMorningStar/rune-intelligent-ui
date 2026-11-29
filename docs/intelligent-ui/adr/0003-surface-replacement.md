# ADR 0003 — Conversation-aware surface replacement

Status — Designed, with implementation deferred pending observable provider behavior.

Use replacement documents as an atomic revision mechanism. A future protocol version can add a host-issued public surface ID and an expected previous revision. The assistant can refer to those values in a subsequent turn. Resolve them against the same server and session, validate the new document and authority as a unit, and reject stale updates without changing the visible surface. The existing transcript remains readable in clients that display its Markdown.

State migration must be explicit. Map declared state names only, require compatible types and destination domains, and initialize every other value from the new document. Retain the prior accepted document and local state for local undo. Reset reinitializes the current revision. A failed or interrupted replacement leaves the accepted revision usable. Do not authorize actions from staged or rejected revisions.

Phase II continues to use independently validated snapshots. The source-bound event guard is a prerequisite for replacement. No patch operations, implicit cross-turn state migration, or write access are needed for the demonstrated interactions.
