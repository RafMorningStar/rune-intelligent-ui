#!/usr/bin/env python3
"""Replay native Rune interactions, with optional screenshots and native trees."""

import argparse
import json
import subprocess
import tempfile
from pathlib import Path

RUNE = Path(__file__).resolve().parent.parent / "opencode-rune"


def tap(t, key):
    return {"t": t, "type": "tap", "key": key}


def key(t, name):
    return {"t": t, "type": "key", "name": name}


def typed(t, text):
    return {"t": t, "type": "type", "text": text, "every": 0.02}


def point(t, element):
    x, y, w, h = element["rect"]
    return {"t": t, "type": "tap", "x": x + w / 2, "y": y + h / 2}


def find(tree, key):
    return next(e for e in tree["elements"] if e.get("key") == key and "ui-live-" in e["path"])


def visible(tree, *phrases):
    rendered = "\n".join(str(e.get(field) or "") for e in tree["elements"] for field in ("text", "label"))
    for phrase in phrases:
        assert phrase in rendered, f"missing {phrase!r}"


def run(binary, out):
    examples = RUNE / "docs/intelligent-ui/examples"
    valid = sorted(p for p in examples.rglob("*.md") if p.stem != "malformed")
    for source in valid:
        subprocess.run([binary, "--check-ui", source], cwd=RUNE, check=True, timeout=30)
    failed = subprocess.run([binary, "--check-ui", examples / "malformed.md"],
                            cwd=RUNE, capture_output=True, text=True, timeout=30)
    assert failed.returncode == 1 and "line" in failed.stdout, failed
    for topic, filename in [(None, "SKILL.md"), ("hint", "HINT.md"), ("live", "LIVE.md"),
                            ("outlines", "OUTLINES.md")]:
        command = [binary, "--ui-skill"] + ([topic] if topic else [])
        actual = subprocess.check_output(command, cwd=RUNE, text=True, timeout=30)
        assert actual == (RUNE / "skills/rune-ui" / filename).read_text(), filename
    schema = subprocess.check_output([binary, "--ui-skill", "schema"], cwd=RUNE, text=True, timeout=30)
    assert json.loads(schema)["$defs"]["Expr"]
    (out / "rune-ui.schema.json").write_text(schema)
    print(f"CLI validated {len(valid)} examples, rejected the malformed action, and exposed skill topics and schema", flush=True)

    def capture(name, scene, *, at=0.9, events=(), screenshot=False, theme="dark", size="1360x1040"):
        tree = out / f"{name}.tree.json"
        command = [binary, "--fixture", RUNE / "apps/desktop/assets/fixture.json",
                   "--scene", scene, "--size", size, "--theme", theme, "--scale", "1",
                   "--fps", "30", "--at", str(at), "--tree", tree]
        if screenshot:
            command += ["--snap", out / f"{name}.png"]
        if events:
            script = out / f"{name}.input.json"
            script.write_text(json.dumps({"events": events}))
            command += ["--script", script]
        result = subprocess.run(command, cwd=RUNE, capture_output=True, text=True, timeout=120)
        if result.returncode or not tree.exists():
            raise RuntimeError(f"{name}: exit {result.returncode}\n{result.stdout}\n{result.stderr}")
        return json.loads(tree.read_text())

    poisson = capture("poisson-v1", "genui-live", screenshot=True)
    visible(poisson, "P(X = x) = 0.1953668")
    assert find(poisson, "rate-range")["role"] == "slider"
    move = [tap(0.5, "rate-range"), key(0.6, "Home"), tap(0.75, "events-range"), key(0.85, "Home")]
    visible(capture("keyboard", "genui-live", at=1.0, events=move), "P(X = x) = 1.0000000")
    visible(capture("reset", "genui-live", at=1.3, events=[*move, tap(1.0, "reset")]), "P(X = x) = 0.1953668")
    drag = {"t": 0.5, "type": "drag", "key": "rate-range", "dx": 180, "dy": 0, "dur": 0.3}
    visible(capture("drag", "genui-live", at=1.0, events=[drag]), "P(X = x) = 2.7482048e-6")
    narrow = capture("poisson-narrow", "genui-live", size="480x1040")
    assert find(narrow, "rate-range")["rect"][1] < find(narrow, "events-range")["rect"][1]
    print("Phase I Poisson keyboard, pointer drag, reset, and narrow sizing passed", flush=True)

    pmf = capture("poisson-pmf", "genui-live-v2", at=1.6, screenshot=True)
    visible(pmf, "0.1953668", "Probability mass")
    assert find(pmf, "math")["role"] == "img"
    assert find(pmf, "point-3")["role"] == "img"
    cdf = capture("poisson-cdf-light", "genui-live-v2", at=1.6, events=[tap(0.6, "choice-1")],
                  screenshot=True, theme="light")
    visible(cdf, "0.4334701", "Cumulative probability", "Std. deviation")
    assert find(cdf, "math")["role"] == "img"
    assert find(pmf, "lambda-range")["rect"][1] == find(pmf, "count-range")["rect"][1]
    grid = capture("poisson-v2-narrow", "genui-live-v2", size="320x1040")
    assert find(grid, "lambda-range")["rect"][1] < find(grid, "count-range")["rect"][1]
    extended = capture("poisson-expanded-range", "genui-live-v2", at=1.3,
                       events=[tap(0.5, "count-range"), key(0.7, "End")])
    visible(extended, "Event count 40")
    assert find(extended, "point-40")["role"] == "img"
    print("Phase II Poisson plots, adaptive range, PMF/CDF, native math, grid wrapping, and both themes passed", flush=True)

    form = capture("form", "genui-config")
    entry = [point(0.5, find(form, "input")), typed(0.6, "server"), tap(0.88, "choice-1"), tap(1.02, "debug")]
    edited = capture("form-edited", "genui-config", at=1.3, events=entry)
    visible(edited, "SERVICE_NAME=server", "ENVIRONMENT=staging", "DEBUG=1")
    copied = capture("form-copied", "genui-config", at=1.8,
                     events=[*entry, point(1.45, find(edited, "copy"))])
    visible(copied, "Copied configuration")
    print("Configuration input, choice, switch, and copy feedback passed", flush=True)

    tree = capture("tree", "genui-tree")
    inserted = capture("tree-insert", "genui-tree", at=1.3, events=[
        point(0.5, find(tree, "input")), key(0.58, "End"), key(0.66, "Backspace"), typed(0.75, "9"), tap(0.98, "insert"),
    ])
    assert find(inserted, "tree-11")["label"] == "9"
    graph = capture("dependency-graph", "genui-architecture", at=1.5,
                    events=[tap(0.5, "expand"), tap(0.8, "parts"), tap(1.1, "explain")])
    visible(graph, "crates/rune-parts parses outlines", "Explain the selected item from the previous interactive surface.")
    sorting = capture("sorting", "genui-sorting", at=1.3, events=[tap(0.5, "forward"), tap(0.75, "forward")])
    visible(sorting, "Swap 4 and 3. Compare 4 and 1.")
    print("Tree insertion, graph expansion and reviewable draft, and sorting steps passed", flush=True)

    visible(capture("invalid", "genui-invalid"), "Readable context preceding",
            "Interactive UI could not be displayed", "Readable context following")
    visible(capture("interrupted", "genui-interrupted"), "Interactive UI was interrupted")
    ordinary = capture("text", "genui-text")
    visible(ordinary, "records staged changes in your local repository")
    assert not any("ui-live-" in e["path"] for e in ordinary["elements"])
    visible(capture("outline", "genui"), "Unit tests")
    pending = capture("stream-pending", "genui-live-stream", at=0.6)
    visible(pending, "Preparing interactive UI")
    assert not any(e.get("key") == "rate-range" and e.get("focusable") for e in pending["elements"])
    completed = capture("stream-complete", "genui-live-stream", at=6)
    visible(completed, "Service configuration")
    assert find(completed, "rate-range")["role"] == "slider"
    assert find(completed, "input")["role"] == "textbox"
    print("Streaming, simultaneous surfaces, interrupted and invalid fallbacks, ordinary Markdown, and legacy outline passed", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=RUNE / "target/debug/opencode-desktop")
    parser.add_argument("--out", type=Path)
    options = parser.parse_args()
    if options.out:
        dest = options.out.resolve()
        dest.mkdir(parents=True, exist_ok=False)
        run(options.binary.resolve(), dest)
    else:
        with tempfile.TemporaryDirectory(prefix="rune-replay-") as directory:
            run(options.binary.resolve(), Path(directory))


if __name__ == "__main__":
    main()
