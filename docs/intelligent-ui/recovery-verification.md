# Phase II recovery verification

## Source integrity

The owner's GitHub branch and the uploaded bundle named the same Phase II commit,
`67a8c5f652adcb9246a66632cb42bd247fa28c01`. Its direct parent is the bundle prerequisite,
`5dc7b9b0f5020dae71efaab79c9530327c2c1f4a`. The Phase II tree is
`93d6773a8b6088ffc7f9f0f390ca86fd3eaf3c6c`. The recovered checkout contains full Git history.
`git bundle verify`, `git fsck --full --no-dangling`, `git verify-pack -s`, and
`git diff --check 5dc7b9b 67a8c5f` passed. The parent-to-Phase-II diff covers 59 files.

The recovered tree contains the native renderer, session and event integration, declarative
protocol, plugin, model hint and skill references, evaluation runner and corpus, deterministic
examples, and design decisions. [Published Phase II commit](https://github.com/RafMorningStar/rune-intelligent-ui/commit/67a8c5f652adcb9246a66632cb42bd247fa28c01)

## Asset inventory

| Asset | Recovery status |
| --- | --- |
| Phase I and II application changes | Recovered from the verified source commit. |
| Protocol compiler, native transcript scenes, examples, and 32-prompt corpus | Recovered from the source commit. |
| Original companion Rust and Python scripts, timing example, and archived verification package | Absent from the upload and current workspace. The protocol, regression, evaluator, and desktop checks were reconstructed against the recovered public APIs and fixtures. The original timing program remains missing. |
| Original before/after screenshots and original generated schema artifact | Absent from the upload. The reconstructed replay captures the v1 Poisson scene again and can generate new Phase II images and schema evidence. |
| Previous Cloud build outputs and logs | Absent. This run builds from pinned sources in the current environment. |

The new companion is maintained on a separate Git branch and cloned beside the application.
The source checkout retains its upstream policy on automated tests. This report references
verification commit `80c57555d3a927a364034b1bc9ad1365b4ef5218`. [Verification branch](https://github.com/RafMorningStar/rune-intelligent-ui/tree/rune-verification)

## Reproduce

Clone both branches side by side.

```sh
git clone --single-branch --branch rune-intelligent-ui \
  https://github.com/RafMorningStar/rune-intelligent-ui.git opencode-rune
git clone --single-branch --branch rune-verification \
  https://github.com/RafMorningStar/rune-intelligent-ui.git rune-ui-verification
```

Install the Linux workflow's native dependencies, Rust 1.99.1, Python 3.10 or later, and a Vulkan
loader and driver for native replay. Rune is pinned to `12e503cefdc236982062c10bb2458a3f4aa92666`,
Ghostty VT to `83fb95624b0439ee660c2679b43b38c8b63769cd`, and Zig to 0.17.0.
[Linux build dependencies](../../.github/workflows/opencode-rune-linux-build.yml)

```sh
(cd opencode-rune && rustup toolchain install)
(cd opencode-rune && CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 \
  cargo build --locked -p opencode-desktop --no-default-features)
cargo +1.99.1 test --locked --manifest-path rune-ui-verification/Cargo.toml
python3 rune-ui-verification/evaluation.py
python3 rune-ui-verification/desktop.py --out native-replay
python3 rune-ui-verification/fixtures.py --out fixture-replay
```

If Zig's package transport fails behind a proxy on Linux x86_64, use the companion's
`prepare-ghostty-linux.sh` to download and verify the pinned archives and prepare the static
library. Run the same locked Cargo command with `GHOSTTY_VT_LIB` pointing to the resulting
`ghostty-out/lib/libghostty-vt.a`. [Linux dependency fallback](https://github.com/RafMorningStar/rune-intelligent-ui/blob/rune-verification/prepare-ghostty-linux.sh)

## Gate results

The pinned Linux desktop build completed on Debian 13 x86_64 with Rust 1.99.1 and
`cargo build --locked -p opencode-desktop --no-default-features`. The Cloud command used
`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `CARGO_NET_GIT_FETCH_WITH_CLI=true`,
and `GHOSTTY_VT_LIB` pointing to the verified static library from the companion fallback.
Cargo reported success after 26m 05s. `ldd` found every required shared library.
The upstream `bash scripts/guardrails.sh` command passed all ten checks.

The 16 reconstructed protocol and regression checks passed. They covered both fixture sets,
bounded malformed input, stale fences and repeated controls, state isolation, Poisson PMF/CDF,
configuration copy payloads, graph draft effects, tree operations, sorting, the editable matrix,
and hidden state-machine transitions.

The companion's `validator` example compiled the production desktop CLI handler without the
renderer. It accepted 13 valid examples, rejected the malformed example with exit 1, and produced
the four checked-in skill texts and a parseable structural schema. Through that handler, the
production evaluation runner passed a loopback check covering scoped requests, cursor pagination,
diagnostics, repair and paired token accounting. The recovered corpus contained 32 unique prompts
across eight categories. The same loopback check passed against the linked desktop binary.

On Debian 13 x86_64, the direct Zig build reported HTTP connection failures and cache hash
mismatches. The companion fallback prepared the Ghostty VT library after verifying the source
and Zig archives and all six package hashes. The system development packages were extracted to
a user-writable sysroot because the Cloud account could not install them system-wide. Several
extracted development symlinks needed their installed Debian runtime targets. A native link probe
passed after that repair. [Build pins and observed package versions](https://github.com/RafMorningStar/rune-intelligent-ui/blob/rune-verification/evidence/environment.txt)

All eight Phase II saved replies rendered through the production evaluator and desktop. A second
fixture mounted two surfaces in the same reply. These replays establish validation and native
rendering for the binomial, compound interest, linked-list, matrix, Poisson, scheduling,
state-machine and traversal examples. The protocol tests separately exercised selected
interactions. The replay counts represent deterministic fixtures. [Fixture results](https://github.com/RafMorningStar/rune-intelligent-ui/blob/80c57555d3a927a364034b1bc9ad1365b4ef5218/evidence/fixture-replay.json)

### Native desktop replay

The replay ran with the Mesa lavapipe software Vulkan driver. It captured the native element tree
and delivered recorded pointer and keyboard events through the desktop fixture entry point.

| Scenario | Observed result |
| --- | --- |
| Phase I Poisson | Drag and keyboard input recomputed the result. Reset restored `0.1953668`. The older layout stacked at 480 px. |
| Phase II Poisson | PMF showed `0.1953668`, CDF showed `0.4334701`, and selecting count 40 expanded the plot. Math appeared as a native typeset element in both themes. The two-column control grid stacked at 320 px. |
| Phase I form | Typing, choice and switch actions recomputed the service configuration. The desktop showed copy feedback and the protocol suite checked the exact text payload. |
| Tree, graph, sorting | Tree insertion added the expected node. Graph expansion and selection produced an editable follow-up draft. Sorting advanced to the expected step. |
| Timeline and compatibility | Pending streaming controls were inert, two completed surfaces mounted in one row, and interrupted or malformed replies kept the expected fallback. A direct reply stayed in Markdown. The legacy outline and Mermaid diagram appeared in the native tree. |

An initial replay expected the Phase II grid to stack at 480 px. The measured usable width was
418 px, enough for two columns. The corrected replay compares the wide layout with a 320 px
viewport and passed. No application code changed for this correction. [Native replay log](https://github.com/RafMorningStar/rune-intelligent-ui/blob/80c57555d3a927a364034b1bc9ad1365b4ef5218/evidence/native-replay.txt)

New 1360 × 1040 captures show the Phase I scene and the two Phase II modes. The screenshots use
deterministic replies. [Phase I Poisson](https://github.com/RafMorningStar/rune-intelligent-ui/blob/80c57555d3a927a364034b1bc9ad1365b4ef5218/evidence/poisson-v1.png) · [Phase II PMF](https://github.com/RafMorningStar/rune-intelligent-ui/blob/80c57555d3a927a364034b1bc9ad1365b4ef5218/evidence/poisson-pmf.png) · [Phase II CDF](https://github.com/RafMorningStar/rune-intelligent-ui/blob/80c57555d3a927a364034b1bc9ad1365b4ef5218/evidence/poisson-cdf-light.png)

## Phase III readiness

The recovered source is ready to serve as the **Linux deterministic baseline** for Phase III.
The source integrity checks, locked desktop build, upstream guardrails, protocol suite, loopback
transport, and native replays passed. The locked build used the Phase II source without runtime
changes. No recovery-related runtime regression was found in the exercised scenarios.

The original timing program and images remain unavailable. Live model generation remains
unmeasured because no provider was configured in the Cloud workspace. macOS, Windows, hardware
GPU acceleration, a system clipboard round trip, and packaged builds remain unverified.
