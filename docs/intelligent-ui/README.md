# Intelligent UI in OpenCode Rune

Phase III keeps the Phase II catalog and adds bounded version 2 replacements, optional saved settings, and a controlled provider evaluation pipeline. See the [Phase III report](phase-iii-report.md) for the current build and replay commands and the [Phase II guide](phase-ii.md) for the original primitives.

Rune renders `ui-live` fences in assistant replies as native interactive surfaces. OpenCode sessions carry the surface as ordinary Markdown text. Models can mix it with the existing `ui` outlines and plain text in the same reply.

## Build and run

Install the toolchain pinned in `rust-toolchain.toml`. On Linux, use the development packages listed in Rune's [Linux build workflow](../../.github/workflows/opencode-rune-linux-build.yml). The terminal dependency also builds the pinned Ghostty VT library and installs Zig on a cold checkout. For an offline build, `GHOSTTY_VT_LIB` accepts a locally built copy of that pinned static library. macOS and Windows use the existing [desktop build instructions](../../apps/desktop/README.md).

```sh
rustup toolchain install
cargo build --locked -p opencode-desktop --no-default-features
target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --scene genui-live
```

The fixture opens an offline conversation with a Poisson explorer. On a headless Linux machine, Rune’s `--tree` and `--snap` modes also need a Vulkan driver. Mesa lavapipe works for deterministic replay without a physical GPU. Drag λ, change the event count using the arrow keys, and use Reset to restore λ = 4 and x = 3. The readout and chart update from the same expression. Each example is an assistant-text fixture supplied to the normal transcript pipeline.

| Scene | What to try |
| --- | --- |
| `genui-live` | At λ = 4 and x = 3 the readout is `0.1953668`. At λ = 0 and x = 0 the probability is one. |
| `genui-live-stream` | Watch Markdown, the chart and a separate form arrive as text deltas. The form has independent state. |
| `genui-tree` | Insert and delete numbers, step through a search, and reset the tree. |
| `genui-architecture` | Expand `session-view` dependencies, select a crate, and draft a follow-up. The composer waits for Send. |
| `genui-config` | Enter a service name, choose an environment, toggle debugging, and copy a valid configuration. |
| `genui-sorting` | Step forward and backward through a bubble sort and reset to the original array. |
| `genui-invalid` | Read both prose segments around a bounded error for an unrecognized action. |
| `genui-interrupted` | Confirm an incomplete fence cannot activate controls. |
| `genui-text` | Check that a direct explanation stays in Markdown. |
| `genui` | Check the existing outline, Markdown, and Mermaid rendering. |

## Enable the skill for a project

Copy `SKILL.md`, `LIVE.md`, and `OUTLINES.md` into the project's `.opencode/skills/rune-ui` directory, or install them in another OpenCode-configured skill directory. The directory and frontmatter name must be `rune-ui`. Leave the built-in **Rune UI** plugin enabled in the app. OpenCode discovers the skill when its project configuration loads. The fixture requires no provider connection. [OpenCode skill discovery](https://opencode.ai/docs/skills/)

```sh
target/debug/opencode-desktop --ui-skill live
target/debug/opencode-desktop --check-ui docs/intelligent-ui/examples/poisson.md
target/debug/opencode-desktop --check-ui docs/intelligent-ui/examples/architecture.md
target/debug/opencode-desktop --check-ui docs/intelligent-ui/examples/malformed.md
```

The checker accepts an assistant reply containing UI, a bare outline, or a bare surface object. The last command should exit with status 1. If a model emits invalid JSON or an unsupported action, the app keeps surrounding prose visible and shows a small error. Closing the fence enables actions. Interrupted open fences are inert.

To try a model, open the project in a live session after installing the skill. The app uses the project's normal OpenCode credentials and skill policy.

```sh
target/debug/opencode-desktop --live
```

## Verification

The sibling `rune-ui-verification` checkout contains the reconstructed protocol assertions, evaluation checks, and Linux desktop replay. The replay runs the actual transcript scenes, validates the skill examples through the binary, and checks the native control and chart updates. The protocol suite checks the clipboard payload. The headless desktop checks the app’s copy confirmation. [Companion checkout and recovery results](recovery-verification.md)

From the workspace containing both folders, run the checks after building Desktop.

```sh
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
python3 rune-ui-verification/desktop.py
```

## Behavior and scope

The surface source persists as ordinary assistant text. Mutable values stay local to the window, scoped to the server, session, timeline row, and fence. Scrolling the row out of view preserves recent edits. A new app process restores the initial values or settings explicitly saved on this device for a version 2 surface. Version 2 replacements in completed replies migrate only compatible fields named in the replacement. The window retains up to 32 edited surfaces and a bounded cache of decoded documents.

The runtime can set state, reset, copy bounded text on a click, or draft context in an empty agent composer. It accepts no filesystem, shell, network, URL, plugin, or agent tool operations. The regular composer handles any request that the user actually submits.

The implemented catalog covers stacked layouts, responsive grids, semantic text and math, form controls, bar and line plots, directed diagrams, ordered numeric trees, and repeated content. A graph can reveal nodes from state and write a selected node ID. The sorting example replays declared snapshots. The ordered tree primitive supports insertion, deletion and stepwise search within five levels. Richer form inputs and scatter plots remain open. [Protocol reference](../../skills/rune-ui/LIVE.md) · [Architecture decision](adr/0001-native-surfaces.md) · [Threat model](threat-model.md)
