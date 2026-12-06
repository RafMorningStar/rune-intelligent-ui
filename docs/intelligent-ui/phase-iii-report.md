# Rune Intelligent UI Phase III verification

The locked Linux desktop build, 25 companion protocol and regression tests, all ten upstream
guardrails, and native revision and restart replays passed. The controlled evaluation runner
passed on a deterministic OpenCode loopback service. No live provider was configured, so this
iteration establishes a reproducible candidate for provider evaluation and leaves production
readiness unproven.

## Source and audit

| Reference | Exact commit |
| --- | --- |
| Upstream bundle prerequisite | `5dc7b9b0f5020dae71efaab79c9530327c2c1f4a` |
| Original Phase II implementation | `67a8c5f652adcb9246a66632cb42bd247fa28c01` |
| Verified Phase II application baseline | `78dc91ae0b2d2ab9906abce51999021df2a4bfe1` |
| Verified Phase II companion baseline | `80c57555d3a927a364034b1bc9ad1365b4ef5218` |
| Phase III application | Branch `rune-intelligent-ui-phase-iii`. The exact commit is in the adjacent `phase-iii-manifest.txt`. |
| Phase III companion | Branch `rune-verification-phase-iii` at `0c9fafb81e40e799c24447df9409be54423a343e`. |

The audit used the verified Phase II application, companion, recovery report, original corpus,
protocol and view code, model-facing references, and ADRs 0001–0004. Phase II already provided
local rendering and validated actions, native accessibility primitives, progressive skill discovery,
and deterministic evidence. Its evaluator could lose a valid candidate when the control failed
and did not separate semantic, numerical, UX, and multi-turn evidence. A parseable document could
become active before its fence closed. Surface edits were scoped to a fence, with no portable
replacement contract or explicit restart settings. Those findings set the implementation order.
The existing native catalog and Phase II reference behavior were retained.
[Phase II recovery report](recovery-verification.md)

## Implementation

| Area | Changed files and behavior |
| --- | --- |
| Model discovery and evidence | `skills/rune-ui/{HINT,SKILL,LIVE}.md`, desktop send and validation CLI, and `docs/intelligent-ui/evaluation/`. Compact context advertises Markdown, math, static diagrams, and interactive surfaces. The project skill exposes details on demand. The corpus retains 32 original prompts and adds 16 held-out cases. The evaluator isolates variant failures, issues at most one categorized repair, measures native mounts, and accepts separate reviewer grades. |
| Protocol and runtime | `crates/rune-parts/src/live/` exports the structural schema, staged diagnostics, numeric filtering, typed migration, and a host-independent chronological revision index. Version 1 remains accepted. |
| Native transcript and storage | `crates/session-view/src/genui/live/` rejects unfinished fences, scopes v2 revisions to completed visible replies, and retires superseded callbacks. Desktop adapters add explicit local Save and Forget settings. A rooted replay scene exercises real profile storage. |
| Independent verification | The companion contains the retained checks, new tests, scripted native replay, benchmark, generated schema, mock evaluation outputs, build logs, and screenshots. It stays outside the upstream application tree. |

A v2 replacement uses the exact current host-issued surface and revision references and an
explicit list of old-to-new writable field mappings. Missing or mismatched fields reject the
transaction. Values outside new domains use the declared defaults. Omitted fields default.
Local Undo restores the previous edit. Reset restores the current document’s initial state.
Whole-document revision rollback remains a separate design task. Saved settings require a native
click and contain only numbers and switches. Restore revalidates the revision and values. This
storage is device-local and a changed server, session, or source identity will affect lookup.
[Protocol reference](../../skills/rune-ui/LIVE.md) · [Revision ADR](adr/0003-surface-replacement.md) · [Threat model](threat-model.md)

## Import and reproduce

Place the bundle and companion archive in a parent directory. Clone the owner's existing
application branch to obtain the exact upstream prerequisite. The cumulative bundle has its own
Phase III ref and does not require a copy of the old Cloud worktree.

```sh
git clone --branch rune-intelligent-ui https://github.com/RafMorningStar/rune-intelligent-ui.git opencode-rune
git -C opencode-rune cat-file -e 5dc7b9b0f5020dae71efaab79c9530327c2c1f4a^{commit}
git -C opencode-rune bundle verify ../rune-intelligent-ui-phase-iii.bundle
git -C opencode-rune fetch ../rune-intelligent-ui-phase-iii.bundle \
  refs/heads/rune-intelligent-ui-phase-iii:refs/heads/rune-intelligent-ui-phase-iii
git -C opencode-rune switch rune-intelligent-ui-phase-iii
tar -xzf rune-ui-verification-phase-iii.tar.gz
sha256sum -c SHA256SUMS
```

The patch is also cumulative. To use it, check out `5dc7b9b0f5020dae71efaab79c9530327c2c1f4a` in
a separate clean checkout and run `git apply --check FILE` before `git apply FILE`. The
self-contained `rune-ui-verification-phase-iii.bundle` is available when the companion's Git
history is needed. Use `git clone -b rune-verification-phase-iii FILE rune-ui-verification`
in place of extracting the archive.

The working build used Rust 1.99.1, locked Cargo dependencies, Zig 0.17.0, pinned Ghostty VT
`83fb95624b0439ee660c2679b43b38c8b63769cd`, and Rune
`12e503cefdc236982062c10bb2458a3f4aa92666`. Install native packages specified in the Linux
workflow, Python 3.10+, and a Vulkan loader and driver. The generated desktop executable is
`opencode-rune/target/debug/opencode-desktop`.
[Linux workflow](../../.github/workflows/opencode-rune-linux-build.yml)

```sh
(cd opencode-rune && rustup toolchain install)
(cd opencode-rune && CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --locked -p opencode-desktop --no-default-features)
(cd opencode-rune && bash scripts/guardrails.sh)
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
python3 rune-ui-verification/evaluation.py --revision --out phase-iii-loopback
python3 rune-ui-verification/desktop.py --out phase-iii-baseline-replay
python3 rune-ui-verification/fixtures.py --out phase-iii-fixture-replay
python3 rune-ui-verification/revision_replay.py --out phase-iii-revision-replay
opencode-rune/target/debug/opencode-desktop --ui-skill schema > rune-ui.schema.json
```

Cloud used the companion's pinned Ghostty fallback. To reproduce when Zig cannot fetch
dependencies directly, run the following in the directory containing both checkouts.

```sh
bash rune-ui-verification/prepare-ghostty-linux.sh "$PWD/rune-build-deps"
(cd opencode-rune && GHOSTTY_VT_LIB="$PWD/../rune-build-deps/ghostty-out/lib/libghostty-vt.a" \
  CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_NET_GIT_FETCH_WITH_CLI=true \
  cargo build --locked -p opencode-desktop --no-default-features)
```

The native replays ran on Debian 13 x86_64 with Mesa lavapipe. Set `VK_DRIVER_FILES` to the
local lavapipe ICD manifest if needed and set `XDG_RUNTIME_DIR` to a user-owned writable runtime
directory. Each replay creates a new output directory. The restart replay uses a scratch-root
SQLite profile and separate application processes.

## Verification results

| Check | Result |
| --- | --- |
| Locked desktop build | Pass. Final cached debug build took 56.44 s. The Phase II cold build is documented in the recovery report. |
| Guardrails | 10/10. |
| Protocol and regression | 25/25, including the 16 baseline cases, revision and persistence validation, bounded filtering, and independent numerical assertions. |
| CLI compatibility | 13 existing valid examples, rejected malformed action, skill topics, and generated schema. |
| Native Phase II mounts | Eight individual fixtures and a two-surface transcript mounted. |
| Native baseline interactions | Poisson PMF/CDF, range, keyboard and pointer, reset, math, responsive grids, light/dark, config, copy feedback, tree insert, graph draft and sorting passed. Ordinary Markdown, legacy outline, invalid and interrupted replies preserved expected behavior. |
| Native Phase III interactions | Pending replacement left old controls active. Completion migrated an edited value of 10 and retired the old UI. Stale replacement was rejected. Local Undo, Save, separate process restore of 12, Forget, and a further restart at initial 2 passed. |
| Deterministic evaluation | One attempted malformed candidate repaired successfully. One valid candidate mounted and its follow-up replacement was accepted by native replay. A separate control-arm HTTP 503 left the candidate and its repair results intact. Token, latency and denominators are preserved in the companion JSON outputs. |

The evidence directory `evidence/phase-iii/` in the companion archive contains complete results
and screenshots. `poisson-v1.png`, `poisson-pmf.png`, and `poisson-cdf-light.png` show baseline
compatibility. `revision-accepted.png` and `revision-restarted.png` show the new behavior. The
composer's model label is fixture metadata. All assistant replies in these images were supplied
by the replay scripts.

### Acceptance scenarios

| Scenario | Evidence and gaps |
| --- | --- |
| Factual question stays in Markdown | Deterministic native text replay passed. Live selection is unmeasured. |
| Requested Poisson explorer | Deterministic native PMF/CDF, pointer, keyboard, and reset passed. The probability is checked independently. Live generation is unmeasured. |
| Poisson grows into a comparison | The generic replacement path passed in desktop and mock OpenCode replay using an adjustable-rate surface. A full distribution comparison and live conversation remain unverified. |
| User state survives restart | Native replay saved 12 to an isolated profile and restored it on restart. |
| Binary search tree | Portable insert, search, and delete verified. Native insertion replay passed. |
| Linked-list pointer inspection | Fixture mounted. Independent actions checked selecting the shared tail and toggling the skip pointer. |
| CPU scheduling | Round-robin fixture mounted and its fixed trace matched a separately computed queue for the declared jobs. Configurable jobs and quantum remain open. |
| Mathematical function explorer | Existing Poisson surfaces and evaluation prompts cover adjustable mathematical exploration. A dedicated generic function explorer remains unverified. |
| Compound interest | Fixture mounted. Balance after each edited assumption matched an independent yearly recurrence, including zero interest. |
| Dashboard with external data | Proposed publication boundary. No host-approved external data adapter is implemented. |
| Validated form and user-approved follow-up | Config invalid-input checks and native draft interaction passed on separate fixtures. End-to-end form submission through an actual provider remains unverified. |
| Diagram revised in a later turn | Graph rendering and generic revisions are verified independently. Diagram-specific multi-turn replay is pending. |
| Complex computation limits | Bounded numeric and expression tests plus unsupported-algorithm corpus probes. No reviewed live workload or separate execution lane. |
| Malformed streamed reply preserves prose | Invalid and interrupted native replays passed. |
| Stale or cross-session action | Native stale replacement replay and independent cross-session revision rejection passed. Dedicated multiple-server native replay remains open. |
| Independent Rune host | The companion links only the portable protocol/runtime for its engine checks. A separate Rune desktop renderer host is deferred. |

### Performance

The companion example runs seven optimized samples of 2,000 operations against the same
Phase I Poisson source. The Cloud machine exposed AMD EPYC 7763 x86_64 with a two-CPU quota.
Results are microseconds per operation, reported as minimum / median / maximum.

| Operation | Phase II | Phase III |
| --- | --- | --- |
| Decode and validate | 29.729 / 36.582 / 40.369 | 34.543 / 38.812 / 60.675 |
| Slider update and 41 values | 12.512 / 13.161 / 14.335 | 13.574 / 14.194 / 16.307 |

The sample medians were about 6% and 8% higher. The spread and shared host limit conclusions.
This benchmark does not time the transcript index, rendering, input-to-paint, long conversations,
memory, startup, or persistence. Run it with the same fixture on each worktree before evaluating
performance targets.

```sh
cargo +1.99.1 run --locked --release --manifest-path rune-ui-verification/Cargo.toml \
  --example benchmark -- opencode-rune/docs/intelligent-ui/examples/poisson.md
```

## Live evaluation and remaining work

Install the Rune skill into a project served by your configured OpenCode v2 instance. Use an
absolute project path, your real configured model ID, and the linked desktop binary. This
experiment controls the advertised hint while sharing the installed skill and renderer between
arms. It does not compare two full application builds.

```sh
project=/absolute/path/to/your/project
mkdir -p "$project/.opencode/skills/rune-ui"
cp opencode-rune/skills/rune-ui/{SKILL,LIVE,OUTLINES}.md "$project/.opencode/skills/rune-ui/"
(cd opencode-rune && python3 docs/intelligent-ui/evaluation/run.py \
  --server http://127.0.0.1:4096 --directory "$project" --model provider/model \
  --suite all --compare phase-ii --render --out evaluation-provider-model)
```

Use the evaluator’s criteria to review actual answers and interactions. The 95% protocol and
mount, 90% selection and functional correctness, and 5% unnecessary UI targets have no live
denominators in this report. The loopback results are deterministic.
[Live evaluation and grading](evaluation/README.md)

| Objective | Status and continuation |
| --- | --- |
| Capability discovery, selection, and autonomous generation | Implemented but blocked from live verification. Run the 48 cases across configured model families, grade interactions and numerical results, and compare both arms. Provider-enforced structured outputs remain optional research. |
| Native rendering and compatibility | Implemented and independently verified on the Linux software-rendered fixtures. |
| Reactive computation and validation | Implemented and independently verified for the preserved and added tests. Larger collections, general aggregation and user-defined computation remain deferred under the current bounded execution model. |
| Stable cross-turn updates | Implemented but partially verified. Native and mock scenarios passed. Live multi-turn evaluation and whole-document revision rollback remain open. |
| Durable state and interrupted streaming | Implemented and independently verified by restart and interruption replays. |
| Richer catalog, visual interaction, and accessibility | Baseline controls and layout verified. Scatter and time-series axes, interaction expansion, and an independent accessibility audit are deferred pending evidence of the most useful additions. |
| External data and executable mini-apps | Deferred with technical justification. Host authorization metadata and a separated execution/runtime threat model are prerequisites. No executable lane was added. |
| Reusable architecture | Implemented but partially verified. The compiler, evaluator, and revision types work in an independent companion. A reusable native renderer host still needs transcript and action integration. |
| Security and performance | Implemented but partially verified. Existing bounded execution and expanded regression evidence are present. Wider fuzzing, multi-server native stress, and end-to-end latency and memory profiles are open. |
| Reproducible build and packaging | Implemented and independently verified for the locked Linux build and cumulative source distribution. Packaged binaries, macOS, Windows, hardware GPU, and system clipboard round trips remain unverified. |

Continue with the paired live evaluation before widening the catalog. Use reviewed failures to
choose improvements in generation, numerical expressiveness, and native interaction. The
architecture review records decisions for eventual bindings and sandboxed applications.
[Generation evidence and architecture decisions](adr/0005-generation-and-evidence.md)
