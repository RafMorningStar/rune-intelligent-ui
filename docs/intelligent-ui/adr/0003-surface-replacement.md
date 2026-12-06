# ADR 0003 — Conversation-aware surface replacement

Status — Implemented for version 2 on Rune's desktop timeline. Whole-revision undo is deferred.

Use a complete document as an atomic replacement. Version 1 remains a standalone surface.
The host issues scoped surface and revision tokens for accepted version 2 documents. Rune mints
them from length-prefixed server, session, row and fence identities and a digest of the exact
wire body. The public tokens identify a document. The visible, completed assistant transcript
provides the authority for callbacks and replacement acceptance. A replacement resolves only
against the current accepted revision in that transcript.

Rune builds the index in chronological order and matches the serialized source at callback time.
The renderer turns a superseded document into a short status in its original reply and presents
the new document in the new reply. Interrupted or rejected replacements leave the last accepted
document and its callbacks in place. The index caps visible messages, inspected text,
and completed candidates. Beyond those limits version 2 stays inert. Version 1 continues through
the existing rendering path. The current adapter caches one index per window by transcript
version, server, session, and rewind point.

State migration maps explicitly declared source and target fields with the same type. Missing
fields and type mismatches reject the transaction. An otherwise compatible value outside the
new domain falls back to the new initial value. The desktop provides Undo last edit, which
reverts one applied local edit. Undoing the accepted document revision itself would require a
host history event interoperable with model references and other windows. This milestone does
not add a second revision history.

Desktop can save an explicit snapshot of numbers and switches to its existing profile database.
Each artifact retains one snapshot bound to the exact saved revision. Up to 32 artifacts are kept,
oldest explicit save first. The host restores only fields that still pass the plan's type and
domain checks. Forget saved settings removes the artifact's saved snapshot. Reset and undo
affect live controls until the user explicitly saves again. Across windows, the latest explicit
save determines the next restore. The application storage layer handles its regular profile
ownership and write recovery. Backend sessions need no new server endpoint.

Ordinary sends attach up to two active references and eight writable names per artifact.
Current edited values, labels and old documents stay out of the capability context. Edited
state can carry forward when the model supplies a compatible mapping. Earlier responses retain
their Markdown, so other clients can read the explanation.
