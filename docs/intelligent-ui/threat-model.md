# Intelligent UI trust boundaries

Assistant fence text is untrusted. The native host owns transcript identity, rendering, input
events, local storage, clipboard policy, and submission of a draft. OpenCode owns model,
project, tool, and permission policy. A structural schema applies to fence contents. The
validated plan and native input checks are the authority for execution.

| Threat | Enforced control | Evidence or remaining work |
| --- | --- | --- |
| Malformed, deeply nested, or oversized documents | Fence scanner and parser limits precede typed decoding. Unknown fields and operation variants fail validation. The native fallback preserves the surrounding Markdown. | Companion parser limits, mutation corpus, and desktop interruption checks. |
| CPU or allocation exhaustion | Chat caps include 48 KiB source, 96 schema nodes, 32 state fields, 64 collection items, 256 repeated nodes, and 40,000 evaluation steps per frame. Each filter predicate consumes the same budget. Unknown, forward, and cyclic state references fail validation. | Companion expression, arithmetic, collection, and limit checks. Long-conversation and burst-input profiling remain open. |
| Out-of-range or hidden events | The portable dispatcher recomputes visibility and indexes, then applies the declared action and validates its write domain. The host verifies the fence and active revision again on callback. | Companion protocol and revision cases, streamed replacement replay. |
| Replay or cross-session replacement | Host-derived identifiers bind server origin, session, row, fence position, and source digest. The chronological index accepts exact current revision only and is rebuilt from completed successful visible replies. A v2 scope over 2,048 messages, 2 MiB of inspected text, or 64 surfaces fails closed. | Stale-resubmission and cross-session tests, multiple-surface replay. Dedicated multi-server native replay is pending. |
| Unauthorized I/O or tool use | The schema allows local state changes, bounded copy, and bounded follow-up draft. Copy needs a native click. Follow-up fills an empty eligible composer and requires the ordinary Send action. Schema text has no link, filesystem, shell, network, credential, plugin, or tool operation. Surrounding Markdown follows the existing application link policy. | Protocol rejection cases and native draft/feedback replay. System clipboard round trips remain untested. |
| Partial streaming or interrupted output | A fence without its closing delimiter stays inert. A v2 replacement is indexed only when its assistant message completed successfully and its document and migration validate. | Closing-fence and interrupted fixtures, streamed replacement replay. |
| Corrupt snapshots or accidental disclosure | The native Save action writes at most 32 numeric/boolean settings records in the current profile. Restore checks the exact revision and domains. The model context carries current references and identifiers only, without labels or values. Forget deletes the artifact’s snapshot. | Type/domain tests and native restart replay. Device storage uses the existing app profile protections. |
| Adversarial data or executable artifacts | No external binding provider or executable lane is registered. The current expression engine interprets a fixed typed operation set. | Proposed binding and execution boundaries in the generation ADR. A future lane needs separate resource and escape testing. |

The revision reference authorizes replacement within the current assistant transcript and is
supplied to the model for that purpose. It is separate from the app's authorization of effects.
Desktop isolation uses Rune's logical server key. Replacing a backing endpoint behind the same
logical sidecar key is outside the verified cross-server boundary. A managed profile that
changes accounts on one logical server should clear saved settings before account reuse.
Assistant-authored labels, prose, and text output can still mislead. Numeric outputs need
independent verification for high-stakes use. The deterministic corpus is regression evidence
and does not establish adversarial coverage exhaustively.
