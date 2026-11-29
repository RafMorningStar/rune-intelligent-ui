# Intelligent UI Phase II

Rune advertises native interactive replies on ordinary desktop sends when the Rune UI plugin is active. The cue travels in model text and the normal composer text remains in OpenCode’s display metadata. The compact root skill points to separate protocol and static outline references. The CLI emits a structural JSON Schema derived from the wire types. `--inspect-ui` reports validation diagnostics. Cross-field semantic validation continues to run in Rust. [Audit](phase-ii-audit.md) · [Provider evaluation](evaluation/README.md)

## Build and exercise

Use Rust 1.99.1, Python 3.10 or newer, and a Linux Vulkan driver such as Mesa lavapipe for offscreen desktop runs. Install the development dependencies listed in Rune's [Linux build workflow](../../.github/workflows/opencode-rune-linux-build.yml). The normal build fetches and verifies Ghostty VT and Zig. For a network-restricted build, set `GHOSTTY_VT_LIB` to a compatible static library built from the pinned version in `crates/terminal/build_support.rs`.

```sh
rustup toolchain install
CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo build --locked -p opencode-desktop --no-default-features

target/debug/opencode-desktop --fixture apps/desktop/assets/fixture.json --scene genui-live-v2
target/debug/opencode-desktop --ui-skill schema > rune-ui.schema.json
for fixture in docs/intelligent-ui/examples/phase-ii/*.md; do
  target/debug/opencode-desktop --check-ui "$fixture" || exit 1
done
```

The Poisson explorer shows a discrete PMF, a CDF, adaptive domain, selected point, descriptive statistics, TeX, and reset. `examples/phase-ii/` also covers a binomial comparison, shared-tail lists, matrix multiplication, a fixed round-robin trace, compound interest, breadth-first traversal, and a three-state pump. These are deterministic protocol documents. The scheduling and traversal examples present concrete traces. The matrix and distributions compute their values as inputs change.

To recover the deliverables in a fresh checkout based on `5dc7b9b`, run `git apply --check /path/to/rune-intelligent-ui.patch` and then `git apply /path/to/rune-intelligent-ui.patch` from the checkout. From its parent directory, run `tar -xzf /path/to/rune-ui-verification.tar.gz` to restore the companion suite beside `opencode-rune`. The sibling layout keeps automated assertions outside the upstream checkout in accordance with its contribution policy. Run the verification commands from that parent directory.

```sh
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
python3 rune-ui-verification/evaluation.py
python3 rune-ui-verification/desktop.py --snapshot poisson-v1.png --phase-ii-snapshot poisson-after.png \
  --light-snapshot poisson-cdf.png
```

The companion suite checks structural mutations, depth and size limits, removal and replacement of source fences, typed expressions, isolated state, and calculations. The loopback contract check covers request handling, repair, and token accounting. The desktop replay exercises the original Rune transcript scenarios plus the new plot, keyboard and pointer input, and typeset math. The original Poisson screenshot comes from the Phase I capture. The replay can reproduce that v1 scene alongside the two Phase II views.

To exercise every new fixture through the native evaluation path, run from the checkout with the same Vulkan driver.

```sh
replay_dir=$(mktemp -d)
for fixture in docs/intelligent-ui/examples/phase-ii/*.md; do
  name=$(basename "$fixture" .md)
  python3 docs/intelligent-ui/evaluation/run.py --replay "$fixture" \
    --out "$replay_dir/$name" || exit 1
done
```

## Changed areas

| Files | Change |
| --- | --- |
| `apps/desktop/src/session/inbox/send.rs` | Compact capability context on normal sends with a renderer. |
| `apps/desktop/src/session/timeline/genui/{skill,demo}.rs` | Skill topics, structural schema, JSON diagnostics, and Poisson scene. |
| `crates/rune-parts/src/live/{expr,fence,mod,schema,validate}.rs` | Bounded collections and structural decoding, exact fence authorization, plot and grid nodes, and typed validation. |
| `crates/session-view/src/genui/` and timeline wiring | Server-scoped event checks, stable grid keys, semantic text styles, math rendering, and themed vector plots. |
| `skills/rune-ui/` | Compact discovery hint, root skill, and progressive references. |
| `docs/intelligent-ui/` | Corpus, runner, examples, audits, and architectural decisions. |

## Boundaries and deferred work

Interactive state is window-local. Reloading a process reinitializes it from the persisted fenced text. Each callback checks the server, session, visible assistant message, text ordinal, and exact completed fence. A copied payload is plain text and a follow-up opens an editable draft for user submission. Existing surrounding Markdown follows Rune’s normal link behavior. The evaluation renderer replays only validated surface fences to keep scripted evaluation separate from remote media.

The v1 additions are backward-compatible in this client. An older client reports unsupported additions with the existing fallback. Cross-turn surface replacement and isolated applications have separate decisions. [Replacement design](adr/0003-surface-replacement.md) · [Sandbox comparison](adr/0004-isolated-mini-apps.md)

The Codex Cloud environment had no configured provider credentials. Live generation rates and human interaction grades are unmeasured. Linux verification uses an offscreen software Vulkan driver. macOS, Windows, and hardware GPU acceleration are unverified. The headless replay observes copy feedback and the Rust suite checks the exact payload. A system clipboard round trip remains unverified.
