# ADR 0001 — Native declarative surfaces in conversation text

Status — Accepted for the MVP.

`ui-live` carries one versioned JSON surface in a fenced assistant text block. The `ui` outline grammar and plugin setting continue to serve existing messages. The common timeline splitter and Rune UI plugin route both formats. Stable component IDs map to Rune element keys. The host bounds payload, expression cost, state and rendered collections before placing the surface. Markdown remains the fallback for ordinary replies.

A single complete document avoids storing protocol mutations in the transcript and supplies atomic validation. Streamed prose and earlier complete surfaces remain visible. An open fence supplies a read-only preview once a complete document is available. A close marker enables actions. A cancelled partial surface shows a bounded status. Consider numbered, transactional patches only if measured time to interaction or in-place updates warrants them.

The runtime evaluates typed expressions over scalars, bounded ordered trees, and indexed collections. It can render the Poisson example using ordinary arithmetic, exponentiation and factorial. Rune controls supply native input and accessibility. User interactions update a bounded, window-local store keyed to the session, message part and fence, with a per-surface revision for memo invalidation. Layout controls use native component keys for local focus, selection and caret state. Restored text reconstructs surfaces at declared defaults. This keeps UI edits out of the provider transcript and session history and avoids writing generated state to disk.

Actions form a closed set. A local event changes declared writable state. The copy capability writes only an evaluated plain-text value on explicit activation. A follow-up capability opens an editable composer draft and relies on the normal Send flow. The core format has no filesystem, network, script, tool, or URL capability. An adapter for MCP Apps would need a separate sandbox and permission review before it exposes any additional capabilities.
