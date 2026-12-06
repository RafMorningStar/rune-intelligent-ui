# Evaluating autonomous generation

The 32 prompts in `prompts.json` are held-out from the fixture examples. They include UI, text, and either-mode cases with interaction rubrics. Run with a normal OpenCode v2 service using a project that can discover the `rune-ui` skill. Set `OPENCODE_SERVER_PASSWORD` and optionally `OPENCODE_SERVER_USERNAME` when your configured service uses Basic authentication. The runner delegates provider and model selection to OpenCode. A run creates fresh sessions, calls the chosen model, and records responses and reported usage in a new local output directory.

```sh
# In the project directory, install the compact skill and separate references.
mkdir -p .opencode/skills/rune-ui
cp /path/to/opencode-rune/skills/rune-ui/{SKILL,LIVE,OUTLINES}.md .opencode/skills/rune-ui/
# Start your configured OpenCode service, then run from the Rune checkout.
python3 docs/intelligent-ui/evaluation/run.py --directory /path/to/project \
  --model provider/model --out evaluation-run --render
```

`--case spinner` or `--limit 4` limits a trial. `--skip-baseline` saves provider calls and omits paired token overhead. The assisted variant sends the same compact hint as the desktop. The plain variant sends the same user prompt without the hint. Sessions deny general actions. The only allow rules are for `rune-ui` skill discovery and reads within its project directory. Use the same compatible server build across comparisons. Models that cannot load the reference can still earn a result from the capability hint, but record that condition when comparing runs.

The report includes denominators for protocol validity, native rendering, appropriate selection, unnecessary UI, recovery, and optional functional review. A failed provider call is counted separately from an invalid or textual answer. An invalid attempted UI receives one repair request, reported separately. Output overhead is the mean paired difference in provider-reported output tokens. The native rendering metric replays validated surfaces in an actual Rune transcript fixture, excluding surrounding remote Markdown media. Enable `--render` on a machine with a supported native renderer. Read the saved Markdown or native trees and replay interactions against each case’s stated rubric before supplying functional grades.

```sh
# Inspect a saved candidate locally, with no provider call.
python3 docs/intelligent-ui/evaluation/run.py --replay evaluation-run/spinner.rune.md \
  --out spinner-replay
# Record reviewed results by case ID, for example {"spinner": true}, then rescore.
python3 docs/intelligent-ui/evaluation/run.py --report evaluation-run/results.json \
  --grades grades.json --out evaluation-reviewed
```

Unrun rendering and unreviewed interaction results have a zero denominator. A `--replay` report is labeled a saved reply replay. It is separate from live generation metrics.

## Phase III controlled runs

The original 32 prompts remain the default regression suite. The 16 new prompts include numeric
checks and two multi-turn cases. Use the same server, model, skill directory, binary, and renderer
settings for each comparison. `--compare phase-ii` uses the verbatim Phase II capability hint
in the control arm. The default control arm uses plain prompts. Repeat this per model and store
each run in its own directory.

```sh
python3 docs/intelligent-ui/evaluation/run.py --server http://127.0.0.1:4096 \
  --directory /path/to/project --model provider/model --suite all --compare phase-ii \
  --render --out evaluation-provider-model
```

For revision cases, the runner supplies tokens for a deterministic native replay session when
the first response contains a version 2 surface. It checks the returned replacement reference
and, with `--render`, whether the real desktop admits the follow-up document in that replay.
The benchmark does not modify the model provider's session schema. Human review still determines
whether the revision preserved the intended choice and improved the answer.

Grade the saved responses independently with a JSON file of case IDs and boolean criteria. The
supported criteria are `functional`, `numeric`, `interaction`, `revision`, and `ux`. A legacy
boolean gives the original interaction grade. Example.

```json
{"sensor-series":{"functional":true,"numeric":false,"interaction":true,"ux":true}}
```

Provider latency covers submission, completion wait, and reply retrieval. Measurements combining
generation and render add the time for a separate headless fixture process. These figures are
not desktop input-to-paint timing. Denominators distinguish attempted, observed, and reviewed
cases. Fixture-service runs are explicitly labeled deterministic loopback.
