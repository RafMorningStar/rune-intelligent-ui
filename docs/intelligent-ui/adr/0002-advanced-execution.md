# ADR 0002 — Keep executable extensions outside native surfaces

Status — Accepted for the MVP.

Use the native expression engine for bounded computation, forms, charts and diagrams. The engine evaluates a closed function vocabulary, rejects unrecognized fields, bounds total work, and exposes validated user action effects. Rune generates layout and accessibility information from strongly typed components. This covers the reference calculator, walkthrough and numeric tree without loading assistant-generated code.

A separately hosted runtime would be needed for user-supplied executable widgets. Two viable lanes have different inputs. MCP Apps provides distribution for a tool-owned app with a sandboxed HTML host and explicit bridge. A WebAssembly worker would suit a Rune-owned computation sandbox with native declarative output. Neither lane is needed to run the documented examples.

Before enabling an execution lane, define an allowlisted host bridge and separate per-surface process or worker. Give the worker memory and instruction or time limits, cap stream and render output, terminate it on scene close or cancellation, and keep it outside the user's filesystem and credentials. Each host-mediated request should identify its originating surface and go through the app's regular user approval. Existing app browser and Luau plugin runtimes serve other trust boundaries and should not receive assistant-generated code by default. [MCP Apps specification](https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx)
