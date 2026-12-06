#!/usr/bin/env python3
"""Check the recovered corpus and exercise the actual evaluator against a loopback service."""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tempfile
import threading
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

from revision_replay import document, fenced

RUNE = Path(__file__).resolve().parent.parent / "opencode-rune"
EVAL = RUNE / "docs/intelligent-ui/evaluation"
EXAMPLES = EVAL.parent / "examples"


def corpus():
    rows = json.loads((EVAL / "prompts.json").read_text())
    assert len(rows) == 32 and len({row["id"] for row in rows}) == 32
    assert sorted(Counter(row["category"] for row in rows).values()) == [4] * 8
    assert {row["expected"] for row in rows} == {"ui", "text", "either"}
    assert all(row["prompt"].strip() for row in rows)
    print("Evaluation corpus has 32 unique cases across eight categories", flush=True)
    return next(row["prompt"] for row in rows if row["id"] == "spinner")


def check_runner(binary, prompt, revise=False, out=None, fail_control=False):
    sessions = {}
    good = (EXAMPLES / "poisson.md").read_text()
    bad = (EXAMPLES / "malformed.md").read_text()

    class OpenCodeFixture(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def receive(self):
            return json.loads(self.rfile.read(int(self.headers["Content-Length"])))

        def send_json(self, value):
            body = json.dumps(value).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            route = urlsplit(self.path).path
            data = self.receive()
            if route == "/api/session":
                assert data["model"] == {"providerID": "local", "id": "fixture"}
                assert data["permissions"][0] == {"action": "*", "resource": "*", "effect": "deny"}
                assert data["permissions"][1] == {"action": "skill", "resource": "rune-ui", "effect": "allow"}
                sid = "baseline" if data["title"].endswith("baseline") else "aided"
                if fail_control and sid == "baseline":
                    self.send_error(503)
                    return
                assert sid not in sessions
                sessions[sid] = []
                self.send_json({"data": {"id": sid}})
            elif route.endswith("/prompt"):
                sid = route.split("/")[-2]
                messages = sessions[sid]
                idx = len(messages)
                if not idx:
                    assert data["metadata"]["displayText"] == prompt
                    assert data["text"].endswith(prompt)
                    assert ("<rune-capability>" in data["text"]) == (sid == "aided" or revise)
                    if revise and sid == "baseline":
                        assert (EVAL / "phase-ii-hint.txt").read_text() in data["text"]
                elif revise:
                    assert "<rune-revisions>" in data["text"]
                    match = re.search(r"surface=([0-9a-f]{32}) revision=([0-9a-f]{32}) writable=rate", data["text"])
                    assert match, data["text"]
                    tokens = dict(zip(("surface", "revision"), match.groups()))
                else:
                    assert "previous fence was rejected" in data["text"]
                    assert data["metadata"]["displayText"] == data["text"]
                    assert "action" not in data["text"]
                if sid == "baseline":
                    reply, count = "A reply in prose.", 10
                elif revise:
                    reply = (fenced("A model-generated first reply.", document("Initial", 10, 2)) if not idx
                             else fenced("The updated reply.", document("Revised", 12, 3, tokens)))
                    count = 21 if not idx else 24
                else:
                    reply, count = (bad, 21) if not idx else (good, 24)
                message_id = f"user-{idx}"
                messages.extend([
                    {"id": message_id, "type": "user"},
                    {"id": f"assistant-{idx}", "type": "assistant",
                     "content": [{"type": "text", "text": reply}], "tokens": {"output": count}},
                    {"id": f"idle-{idx}", "type": "idle", "outcome": "succeeded"},
                ])
                self.send_json({"data": {"id": message_id}})
            else:
                assert route.endswith("/wait"), route
                self.send_json({})

        def do_GET(self):
            url = urlsplit(self.path)
            messages = sessions[url.path.split("/")[-2]]
            if not any(word.startswith("cursor=") for word in url.query.split("&")):
                self.send_json({"data": messages[:1], "cursor": {"next": "next / second"}})
            else:
                self.send_json({"data": messages[1:], "cursor": {}})

    with ThreadingHTTPServer(("127.0.0.1", 0), OpenCodeFixture) as server:
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            with tempfile.TemporaryDirectory(prefix="rune-evaluation-contract-") as temp:
                dest = Path(temp) / "evaluation"
                endpoint = f"http://127.0.0.1:{server.server_port}"
                case = "poisson-comparison" if revise else "spinner"
                command = [sys.executable, EVAL / "run.py", "--binary", binary, "--server", endpoint,
                           "--model", "local/fixture", "--case", case, "--out", dest, "--fixture-service"]
                if revise:
                    command += ["--compare", "phase-ii", "--render"]
                subprocess.run(command, check=True, timeout=180)
                report = json.loads((dest / "results.json").read_text())
                if out is not None:
                    name = "comparison-provider-failure" if fail_control else case
                    shutil.copyfile(dest / "results.json", out / f"{name}.json")
                metrics = report["metrics"]
                assert report["source"] == "deterministic loopback", report
                assert metrics["completed"] == 1, report
                assert metrics["latency_samples"] == 1, report
                if fail_control:
                    comparison = report["comparison_metrics"]
                    assert comparison["attempted"] == 1 and comparison["completed"] == 0, report
                    assert comparison["failures"]["provider"] == 1, report
                    assert metrics["recovery"] == {"passed": 1, "total": 1}, report
                    print("Failed comparison counted without discarding a completed candidate", flush=True)
                    return
                assert metrics["mean_output_token_overhead"] == 11 and metrics["token_pairs"] == 1, report
                if revise:
                    for name in ("valid_protocol", "structural_validity", "semantic_validity", "successful_native_render",
                                 "correct_replacement_reference", "native_revision_acceptance"):
                        assert metrics[name] == {"passed": 1, "total": 1}, report
                    print("Controlled Phase II comparison and native acceptance of a mock revision passed", flush=True)
                    return
                assert metrics["valid_protocol"] == {"passed": 0, "total": 1}, report
                assert metrics["recovery"] == {"passed": 1, "total": 1}, report
                assert metrics["successful_native_render"]["total"] == 0, report
                assert metrics["functional_interaction"]["total"] == 0, report
                assert report["cases"][0]["recovery_tokens"] == 24, report
        finally:
            server.shutdown()
            thread.join()
    print("Loopback pagination, scoped request, diagnostics, repair, and token accounting passed", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=RUNE / "target/debug/opencode-desktop")
    parser.add_argument("--corpus-only", action="store_true")
    parser.add_argument("--revision", action="store_true", help="also verify a native multi-turn comparison")
    parser.add_argument("--out", type=Path, help="save deterministic metrics in a new directory")
    options = parser.parse_args()
    prompt = corpus()
    if not options.corpus_only:
        binary = options.binary.resolve()
        if options.out is not None:
            options.out.mkdir(parents=True, exist_ok=False)
        check_runner(binary, prompt, out=options.out)
        check_runner(binary, prompt, out=options.out, fail_control=True)
        if options.revision:
            phase_three = json.loads((EVAL / "phase-iii-prompts.json").read_text())
            assert len(phase_three) == 16 and len({row["id"] for row in phase_three}) == 16
            check_runner(binary, next(row["prompt"] for row in phase_three if row["id"] == "poisson-comparison"),
                         revise=True, out=options.out)


if __name__ == "__main__":
    main()
