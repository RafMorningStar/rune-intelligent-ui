#!/usr/bin/env python3
"""Check native rendering of every Phase II fixture through the production evaluator."""

import argparse
import json
import subprocess
import sys
from pathlib import Path

RUNE = Path(__file__).resolve().parent.parent / "opencode-rune"
UI = RUNE / "docs/intelligent-ui"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=RUNE / "target/debug/opencode-desktop")
    parser.add_argument("--out", type=Path, required=True)
    options = parser.parse_args()
    out = options.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    results = {}

    def replay(name, source, expected):
        dest = out / name
        subprocess.run([sys.executable, UI / "evaluation/run.py", "--binary", options.binary.resolve(),
                        "--replay", source, "--out", dest], check=True, timeout=120)
        report = json.loads((dest / "results.json").read_text())
        assert report == {"source": "saved reply replay", "validated": expected, "rendered": expected}, report
        results[name] = report
        print(f"{name} rendered {expected} native surface(s)", flush=True)

    examples = sorted((UI / "examples/phase-ii").glob("*.md"))
    assert len(examples) == 8
    for example in examples:
        replay(example.stem, example, 1)
    text = out / "two.md"
    text.write_text("\n\n".join(
        "```ui-live\n" + json.dumps({
            "version": 1,
            "root": {"component": "text", "id": "title", "value": {"op": "literal", "value": title}},
        }) + "\n```" for title in ("First surface", "Second surface")
    ))
    replay("two-surfaces", text, 2)
    (out / "summary.json").write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
