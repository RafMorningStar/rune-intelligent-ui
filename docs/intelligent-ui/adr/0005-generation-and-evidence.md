# ADR 0005 — Provider-neutral generation and native validation

Status — Implemented as a controlled Phase III experiment. Live model quality remains unmeasured.

Keep prose and bounded declarative surfaces in the same assistant reply. Advertise when a
surface is useful in a compact capability hint and expose the full grammar on demand. A model
that cannot access the skill can fall back to prose. Keep structural diagnostics, semantic
validation, native mount evidence and independently reviewed quality separate in the evaluator.

| Public approach | Decision for Rune |
| --- | --- |
| Google A2UI | Adopt its host-owned component catalog boundary. Keep Rune's nested document and independent local evaluator. In-stream property updates would add protocol and authority transitions before they improve an observed task. [A2UI overview](https://a2ui.org/concepts/overview/) |
| AI SDK generative UI | Its tool calls can map to product components. Rune keeps its provider-independent reply surface and can add trusted tool-owned data through a separate interface once a host contract exists. [Vercel AI SDK](https://ai-sdk.dev/docs/ai-sdk-ui/generative-user-interfaces) |
| AG-UI | Snapshot and delta events illustrate revision versus state boundaries. Rune uses atomic validated snapshots, with local state kept outside the message text. This fits the existing OpenCode turn transport. [AG-UI events](https://docs.ag-ui.com/concepts/events) |
| Adaptive Cards | The versioned schema and host-rendered components support stable authoring across versions. Rune retains its closed reactive expressions for local calculation and validates domains separately. [Adaptive Cards schema](https://learn.microsoft.com/en-us/adaptive-cards/authoring-cards/card-schema) |
| OpenAI Structured Outputs | A schema-constrained provider adapter may improve structure where supported. Rune's OpenCode v2 transport accepts mixed replies and spans providers. The toolchain publishes a machine-readable schema and applies host validation to every reply. [Structured Outputs](https://platform.openai.com/docs/guides/structured-outputs) |
| MCP Apps and OpenAI widget guidance | Tool-owned UI with an explicit bridge is an appropriate candidate for separately installed capabilities. Extending that trust to assistant-generated code would require a separate runtime and permission model. [MCP Apps](https://github.com/modelcontextprotocol/ext-apps) · [OpenAI MCP server and widget guidance](https://developers.openai.com/plugins/build/mcp-server) |
| Sandboxed WebAssembly | Instruction and memory limits plus capability-scoped imports make a computation worker plausible. Rune already uses an isolated fixed math module. No executable lane is shipped. A worker would need representative gaps, lifecycle tests, and bounded output first. [Wasmtime security](https://docs.wasmtime.dev/security.html) · [Rune math](https://github.com/anomalyco/rune/blob/12e503cefdc236982062c10bb2458a3f4aa92666/crates/rune-kit/src/math/mod.rs) |

Phase II's evaluator mixed candidate and comparison failures and measured mounted UI separately
from only one ad hoc interaction grade. Phase III isolates comparison failures, records structural
and semantic outcomes, timestamps the response and fixture replay, and supports separate
functional, numeric, interaction, revision, and design reviews. The evaluator sends one
categorized repair at most. The desktop keeps malformed neighbors in the transcript with their
own fallback and leaves all incomplete applications inert.

## Data and execution decisions

OpenCode's ordinary assistant text does not provide a trusted dataset handle. Model-authored
field names and arbitrary tool output have the same authority as that text. A future binding
adapter should admit only a host-authorized, immutable typed snapshot associated with the
selected server, session and originating message. It should expose an opaque ID, an allowlisted
column schema and no more than the document's collection limit. The host should filter sensitive
columns before publishing the snapshot. A missing, expired or unauthorized binding should
evaluate as unavailable. Refresh should publish a new immutable version with a validated surface
replacement. Bindings should never let a local interaction refresh, call the tool, or write a
trusted dataset directly. This needs a documented server-side publication and authorization
contract before any resolver goes into the desktop.

Native vectors and the existing typed expression engine suit small educational and operational
views and ship with the current renderer. A constrained scripting worker would allow richer
computations but adds its own budgeting, language, and lifecycle maintenance. A standalone
JavaScript or WebView sandbox would add bundle and patch surface, distinct layout and
accessibility, and platform-specific isolation. WASM with explicit host imports and bounded
memory fits isolated computation if a measured workload requires it. MCP Apps fit installed,
tool-owned experiences with their own bridge and consent. Keep all of these out of the
conversation render process until a concrete task, denial-of-service tests, and portability
measurements justify one implementation.
