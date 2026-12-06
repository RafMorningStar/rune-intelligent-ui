#!/usr/bin/env python3
"""Compare Rune-assisted and plain prompts using the configured OpenCode v2 service."""

import argparse
import base64
import hashlib
import json
import os
import statistics
import subprocess
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
BODY_LIMIT = 8 * 1024 * 1024


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def save_json(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


class EmptyGeneration(ValueError):
    pass


class OpenCode:
    def __init__(self, url, timeout):
        parsed = urllib.parse.urlsplit(url)
        if parsed.scheme not in {"http", "https"} or not parsed.hostname or parsed.username or parsed.password:
            raise ValueError("server must be an HTTP(S) URL without embedded credentials")
        if parsed.scheme == "http" and parsed.hostname not in {"127.0.0.1", "localhost", "::1"}:
            raise ValueError("nonlocal OpenCode servers require HTTPS")
        self.opener = urllib.request.build_opener(NoRedirect)
        self.base = url.rstrip("/")
        self.timeout = timeout
        self.headers = {"Content-Type": "application/json"}
        password = os.environ.get("OPENCODE_SERVER_PASSWORD")
        if password:
            user = os.environ.get("OPENCODE_SERVER_USERNAME", "opencode")
            self.headers["Authorization"] = "Basic " + base64.b64encode(f"{user}:{password}".encode()).decode()

    def call(self, method, path, data=None):
        request = urllib.request.Request(self.base + path, method=method, headers=self.headers,
                                         data=None if data is None else json.dumps(data).encode())
        with self.opener.open(request, timeout=self.timeout) as response:
            body = response.read(BODY_LIMIT + 1)
        if len(body) > BODY_LIMIT:
            raise ValueError("OpenCode response exceeded 8 MiB")
        return json.loads(body) if body else None

    def session(self, title, directory, model, agent):
        response = self.call("POST", "/api/session", {
            "title": title, "location": {"directory": str(directory)}, "agent": agent,
            "model": model, "permissions": [
                {"action": "*", "resource": "*", "effect": "deny"},
                {"action": "skill", "resource": "rune-ui", "effect": "allow"},
                {"action": "read", "resource": str(directory / ".opencode/skills/rune-ui/*"), "effect": "allow"},
            ],
        })
        return urllib.parse.quote(response["data"]["id"], safe="")

    def messages(self, session, after=None):
        seen = []
        cursors = set()
        query = "order=asc&limit=100"
        while True:
            page = self.call("GET", f"/api/session/{session}/message?{query}")
            seen.extend(page["data"])
            if len(seen) > 1000:
                raise ValueError("evaluation turn exceeded 1,000 messages")
            cursor = (page.get("cursor") or {}).get("next")
            if not cursor:
                break
            if cursor in cursors or len(cursors) >= 100:
                raise ValueError("invalid or excessive message pagination")
            cursors.add(cursor)
            query = urllib.parse.urlencode({"cursor": cursor, "limit": 100})
        start = 0 if after is None else next(i + 1 for i, msg in enumerate(seen) if msg["id"] == after)
        return seen[start:]

    def turn(self, session, prompt, model_text):
        result = self.call("POST", f"/api/session/{session}/prompt", {
            "text": model_text, "metadata": {"displayText": prompt, "comments": []},
        })
        self.call("POST", f"/api/experimental/session/{session}/wait", {})
        messages = self.messages(session, result["data"]["id"])
        assistant = [msg for msg in messages if msg["type"] == "assistant"]
        reply = "\n\n".join(part["text"] for msg in assistant for part in msg.get("content", [])
                             if part.get("type") == "text")
        tokens = [msg.get("tokens", {}).get("output") if msg.get("tokens") else None for msg in assistant]
        output_tokens = sum(tokens) if tokens and all(isinstance(n, (int, float)) for n in tokens) else None
        outcomes = [msg.get("outcome") for msg in messages if msg["type"] == "idle"]
        if outcomes and outcomes[-1] != "succeeded":
            raise ValueError(f"provider turn ended with {outcomes[-1]}")
        if not assistant or not reply.strip():
            raise EmptyGeneration("provider returned no assistant text")
        return reply, output_tokens


def cli(binary, flags, source=None):
    return subprocess.check_output([binary, *flags], input=source, text=True, timeout=30, encoding="utf-8")


def inspect(binary, text):
    return json.loads(cli(binary, ["--inspect-ui"], text))


def fixture_surfaces(reply, surfaces):
    # Preserve exactly the validated fence bodies. Ordinary model Markdown may contain remote
    # media and is intentionally excluded from this local rendering metric.
    lines = reply.split("\n")
    bodies = []
    for item in surfaces:
        after = "\n".join(lines[item["line"]:]).encode("utf-8")
        body = after[:item["bytes"]].decode("utf-8")
        bodies.append(f"````ui-live\n{body}````\n")
    return "\n".join(bodies)


def revision_context(binary, hosted_reply, session):
    lines = hosted_reply.split("\n")
    references = []
    for surface in inspect(binary, hosted_reply)["surfaces"]:
        if surface.get("version") != 2 or surface.get("replace"):
            continue
        # The replay host is sidecar, with a deterministic fixture session and row ID.
        seed = hashlib.sha256()
        for field in ("sidecar", session, "t-msg_zzruneeval1-0"):
            value = field.encode("utf-8")
            seed.update(len(value).to_bytes(8, "big"))
            seed.update(value)
        seed.update(surface["line"].to_bytes(8, "big"))
        body = "\n".join(lines[surface["line"]:]).encode("utf-8")[:surface["bytes"]]
        seed.update(hashlib.sha256(body).digest())
        def token(kind):
            part = seed.copy()
            part.update(kind)
            return part.hexdigest()[:32]
        references.append((token(b"surface"), token(b"revision"), ",".join(surface["writable"])))
    return references[-2:][::-1]


def render(binary, prompt, reply, dest, followup=None):
    fixture = read_json(REPO / "apps/desktop/assets/fixture.json")
    sid = fixture["open"]
    messages = [
        {"id": "msg_zzruneeval0", "type": "user", "text": prompt, "time": {"created": 1}},
        {"id": "msg_zzruneeval1", "type": "assistant", "agent": "build", "finish": "stop",
         "content": [{"type": "text", "text": reply}], "time": {"created": 2, "completed": 3}},
    ]
    if followup:
        query, answer = followup
        messages += [
            {"id": "msg_zzruneeval2", "type": "user", "text": query, "time": {"created": 4}},
            {"id": "msg_zzruneeval3", "type": "assistant", "agent": "build", "finish": "stop",
             "content": [{"type": "text", "text": answer}], "time": {"created": 5, "completed": 6}},
        ]
    fixture.update({"messages": {sid: messages}, "running": [], "requests": [], "stream": {}})
    with tempfile.TemporaryDirectory(prefix="rune-evaluation-") as scratch:
        path = Path(scratch) / "run.json"
        save_json(path, fixture)
        subprocess.run([binary, "--fixture", path, "--scene", "session", "--size", "1360x1040", "--scale", "1",
                        "--fps", "30", "--at", "1.0", "--tree", dest], check=True, timeout=90,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elements = read_json(dest)["elements"]
    wrappers = {element["path"] for element in elements
                if (element.get("key") or "").startswith("ui-live-")
                and (not followup or "/t-msg_zzruneeval3-0/" in element["path"])}
    rendered = set()
    for element in elements:
        key = element.get("key") or ""
        parent = element["path"].rsplit("/", 1)[0]
        native = key.startswith("t-") and "-interactive-" in key
        if parent in wrappers and (native or key.startswith("luau:rune-ui:code:outline:")):
            rendered.add(parent)
    return len(rendered)


def summarize(rows):
    completed = [r for r in rows if "error" not in r]
    ui = [r for r in completed if r["surfaces"]]
    valid = [r for r in ui if r["protocol_valid"]]
    renderable = [r for r in ui if r["rendered"] is not None]
    reviewed = [r for r in ui if r.get("interaction_grade") is not None]
    plain = [r for r in completed if r["expected"] == "text"]
    repaired = [r for r in ui if r.get("recovery_valid") is not None]
    tokens = [r["output_tokens"] - r["baseline_tokens"] for r in completed
              if r["output_tokens"] is not None and r["baseline_tokens"] is not None]
    def rate(items, predicate):
        return {"passed": sum(bool(predicate(item)) for item in items), "total": len(items)}
    quality = {criterion: rate([r for r in ui if criterion in r.get("review", {})],
                              lambda row: row["review"][criterion])
               for criterion in ("functional", "numeric", "interaction", "revision", "ux")}
    latencies = [r["latency_ms"] for r in completed if r.get("latency_ms") is not None]
    rendered_latencies = [r["latency_ms"] + r["render_latency_ms"] for r in renderable
                          if "latency_ms" in r and "render_latency_ms" in r]
    structurally_valid = [r for r in ui if len(r["surfaces"]) <= 6 and
                          all(s.get("stage") not in {"structure", "resource"} for s in r["surfaces"])]
    followups = [r for r in completed if "followup_valid" in r]
    referential = [r for r in followups if "replacement_reference" in r]
    rendered_revisions = [r for r in referential if "replacement_native" in r]
    return {
        "completed": len(completed), "attempted": len(rows),
        "valid_protocol": rate(ui, lambda r: r["protocol_valid"]),
        "structural_validity": rate([r for r in ui if all("stage" in s for s in r["surfaces"])],
                                    lambda r: r in structurally_valid),
        "semantic_validity": rate([r for r in structurally_valid if all("stage" in s for s in r["surfaces"])],
                                  lambda r: r["protocol_valid"]),
        "successful_native_render": rate(renderable, lambda r: r["rendered"] == r.get("render_expected", len(r["surfaces"]))),
        "all_protocol_valid_rendered": rate([r for r in valid if r["rendered"] is not None],
                                           lambda r: r["rendered"] == len(r["surfaces"])),
        "functional_interaction": rate(reviewed, lambda r: r["interaction_grade"]),
        "appropriate_selection": rate(completed, lambda r: r["expected"] == "either" or (bool(r["surfaces"]) if r["expected"] == "ui" else not any_ui(r))),
        "unnecessary_ui": rate(plain, any_ui),
        "recovery": rate(repaired, lambda r: r["recovery_valid"]),
        "mean_output_token_overhead": statistics.mean(tokens) if tokens else None,
        "token_pairs": len(tokens),
        "latency_ms_median": statistics.median(latencies) if latencies else None,
        "latency_samples": len(latencies),
        "generation_and_render_ms_median": statistics.median(rendered_latencies) if rendered_latencies else None,
        "generation_and_render_samples": len(rendered_latencies),
        "followup_protocol_validity": rate(followups, lambda r: r["followup_valid"]),
        "correct_replacement_reference": rate(referential, lambda r: r["replacement_reference"]),
        "native_revision_acceptance": rate(rendered_revisions, lambda r: r["replacement_native"]),
        "reviewed_quality": quality,
        "failures": {stage: sum(r.get("failure_stage") == stage for r in rows)
                     for stage in ("provider", "generation", "inspection", "protocol", "render")},
    }


def any_ui(row):
    return bool(row["surfaces"] or row.get("legacy_fences"))


def protocol_valid(surfaces):
    return bool(surfaces and len(surfaces) <= 6 and all(item["error"] is None for item in surfaces))


REVIEW = {"functional", "numeric", "interaction", "revision", "ux"}


def apply_review(row, grade):
    if type(grade) is bool:
        row["interaction_grade"] = grade
    elif grade is not None:
        row["review"] = grade
        if "interaction" in grade:
            row["interaction_grade"] = grade["interaction"]


def repair_instruction(surfaces):
    # Stages and line numbers come from the validator. Never reuse arbitrary assistant text.
    kinds = {"structure": "check the fence and JSON shape", "semantics": "check identifiers, domains and types",
             "resource": "reduce document size or nesting"}
    issues = [f"line {item.get('error_line') or item['line']} ({kinds.get(item.get('stage'), 'check the protocol')})"
              for item in surfaces if item["error"]][:3]
    reason = ", ".join(issues) or "too many surfaces"
    return (f"Please regenerate a complete Rune reply. The previous fence was rejected at {reason}. "
            "Use one closed fence and the rune-ui reference, or explain the result in ordinary prose.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=REPO / "target/debug/opencode-desktop")
    parser.add_argument("--server", default="http://127.0.0.1:4096")
    parser.add_argument("--model", help="provider/model as configured in the OpenCode service")
    parser.add_argument("--agent", default="build")
    parser.add_argument("--directory", type=Path, default=REPO)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--limit", type=int)
    original = read_json(HERE / "prompts.json")
    phase_three = read_json(HERE / "phase-iii-prompts.json")
    parser.add_argument("--case", choices=[row["id"] for row in original + phase_three])
    parser.add_argument("--suite", choices=("original", "phase-iii", "all"), default="original")
    parser.add_argument("--compare", choices=("plain", "phase-ii"), default="plain")
    parser.add_argument("--fixture-service", action="store_true", help="label a deterministic loopback run")
    parser.add_argument("--timeout", type=int, default=180)
    parser.add_argument("--skip-baseline", action="store_true")
    parser.add_argument("--render", action="store_true", help="verify candidate surfaces with Rune's native fixture renderer")
    parser.add_argument("--grades", type=Path, help="case IDs mapped to boolean or criterion-by-criterion reviewer grades")
    parser.add_argument("--replay", type=Path, help="validate and render a saved reply without contacting a provider")
    parser.add_argument("--report", type=Path, help="re-score saved results with grades without contacting a provider")
    args = parser.parse_args()
    grades = read_json(args.grades) if args.grades else {}
    if not isinstance(grades, dict) or any(type(value) is not bool and
            (not isinstance(value, dict) or value.keys() - REVIEW or
             any(type(v) is not bool for v in value.values())) for value in grades.values()):
        parser.error("--grades requires boolean grades or objects with known boolean criteria")
    args.out.mkdir(parents=True, exist_ok=False)
    if args.replay:
        binary = args.binary.resolve()
        reply = args.replay.read_text(encoding="utf-8")
        surfaces = inspect(binary, reply)["surfaces"]
        if not protocol_valid(surfaces):
            raise SystemExit(f"reply contains invalid interactive surfaces: {surfaces}")
        count = render(binary, "Replay of a saved reply", fixture_surfaces(reply, surfaces), args.out / "native.tree.json")
        save_json(args.out / "results.json", {"source": "saved reply replay", "validated": len(surfaces), "rendered": count})
        if count != len(surfaces):
            raise SystemExit("not every surface rendered")
        return
    if args.report:
        prior = read_json(args.report)
        rows = prior["cases"]
        for row in rows:
            apply_review(row, grades.get(row["id"]))
        save_json(args.out / "results.json", {**prior, "metrics": summarize(rows), "cases": rows})
        return
    if not args.model or "/" not in args.model:
        parser.error("specify --model provider/model")
    provider, model_id = args.model.split("/", 1)
    model = {"providerID": provider, "id": model_id}
    client = OpenCode(args.server, args.timeout)
    binary = args.binary.resolve()
    hint = cli(binary, ["--ui-skill", "hint"])
    prior_hint = (HERE / "phase-ii-hint.txt").read_text(encoding="utf-8") if args.compare == "phase-ii" else ""
    selected = {"original": original, "phase-iii": phase_three, "all": original + phase_three}[args.suite]
    cases = ([row for row in original + phase_three if row["id"] == args.case] if args.case else selected)[:args.limit]
    rows = []
    for case_number, case in enumerate(cases):
        prompt = case["prompt"]
        name = case["id"]
        row = {**case, "output_tokens": None, "baseline_tokens": None, "rendered": None,
               "interaction_grade": None}
        apply_review(row, grades.get(name))
        print(name, flush=True)
        def run_variant(assisted):
            variant = "rune" if assisted else "baseline"
            session = client.session(f"Rune evaluation {name} {variant}", args.directory.resolve(), model, args.agent)
            capability = hint if assisted else prior_hint
            text = f"<rune-capability>\n{capability}</rune-capability>\n\n{prompt}" if capability else prompt
            start = time.monotonic()
            reply, tokens = client.turn(session, prompt, text)
            latency = round((time.monotonic() - start) * 1000, 2)
            (args.out / f"{name}.{variant}.md").write_text(reply, encoding="utf-8")
            return session, reply, tokens, latency

        failures = (ValueError, KeyError, StopIteration, TypeError, OSError, subprocess.SubprocessError)

        def baseline():
            row["baseline"] = {}
            baseline_stage = "provider"
            try:
                _, reply, row["baseline_tokens"], row["baseline_latency_ms"] = run_variant(False)
                baseline_stage = "inspection"
                result = inspect(binary, reply)
                result["protocol_valid"] = protocol_valid(result["surfaces"])
                if result["surfaces"] and not result["protocol_valid"]:
                    result["failure_stage"] = "protocol"
                row["baseline"] = result
            except failures as error:
                row["baseline"] = {"error": type(error).__name__,
                                   "failure_stage": "generation" if isinstance(error, EmptyGeneration) else baseline_stage}

        # A failed comparison stays independent of the candidate, in either experiment order.
        if not args.skip_baseline and case_number % 2:
            baseline()
        stage = "provider"
        try:
            session, response, row["output_tokens"], row["latency_ms"] = run_variant(True)
            stage = "inspection"
            row.update(inspect(binary, response))
            row["protocol_valid"] = protocol_valid(row["surfaces"])
            if row["surfaces"] and not row["protocol_valid"]:
                row["failure_stage"] = "protocol"
            candidates = [item for item in row["surfaces"][:6] if not item["error"]]
            if args.render and candidates:
                row["render_expected"] = len(candidates)
                begin = time.monotonic()
                try:
                    row["rendered"] = render(binary, prompt, fixture_surfaces(response, candidates), args.out / f"{name}.tree.json")
                except failures as error:
                    row["rendered"] = 0
                    row["render_error"] = type(error).__name__
                row["render_latency_ms"] = round((time.monotonic() - begin) * 1000, 2)
                if row["rendered"] != len(candidates):
                    row.setdefault("failure_stage", "render")
            if row["surfaces"] and not row["protocol_valid"]:
                row["recovery_valid"] = False
                try:
                    repair = repair_instruction(row["surfaces"])
                    repaired, row["recovery_tokens"] = client.turn(session, repair, repair)
                    (args.out / f"{name}.repair.md").write_text(repaired, encoding="utf-8")
                    row["recovery_valid"] = protocol_valid(inspect(binary, repaired)["surfaces"])
                except failures as error:
                    row["recovery_error"] = type(error).__name__
            if row["protocol_valid"] and case.get("followup"):
                try:
                    hosted = fixture_surfaces(response, row["surfaces"])
                    fixture_session = read_json(REPO / "apps/desktop/assets/fixture.json")["open"]
                    refs = revision_context(binary, hosted, fixture_session)
                    context = "\n".join(f"surface={surface} revision={revision} writable={fields}"
                                        for surface, revision, fields in refs)
                    query = case["followup"]
                    model_text = query if not refs else (f"<rune-revisions>\nUse these references only when this request revises a surface. See LIVE.md.\n{context}\n</rune-revisions>\n\n{query}")
                    followup, row["followup_tokens"] = client.turn(session, query, model_text)
                    (args.out / f"{name}.followup.md").write_text(followup, encoding="utf-8")
                    updated = inspect(binary, followup)["surfaces"]
                    row["followup_valid"] = protocol_valid(updated)
                    matches = [item for item in updated if item.get("replace") and any(
                        item["replace"] == {"surface": surface, "revision": revision} for surface, revision, _ in refs)]
                    row["replacement_reference"] = row["followup_valid"] and bool(matches)
                    if args.render and row["replacement_reference"]:
                        row["replacement_native"] = False
                        revision_only = fixture_surfaces(followup, matches)
                        row["replacement_native"] = render(binary, prompt, hosted, args.out / f"{name}.followup.tree.json",
                                                            (query, revision_only)) == len(matches)
                except failures as error:
                    row.setdefault("followup_valid", False)
                    row.setdefault("replacement_reference", False)
                    row["followup_error"] = type(error).__name__
        except failures as error:
            row.update(error=type(error).__name__, failure_stage="generation" if isinstance(error, EmptyGeneration) else stage)
        if not args.skip_baseline and not case_number % 2:
            baseline()
        rows.append(row)
        comparison = [{"expected": row["expected"], **row["baseline"],
                       "output_tokens": row["baseline_tokens"], "baseline_tokens": None,
                       "latency_ms": row.get("baseline_latency_ms"), "rendered": None}
                      for row in rows if "baseline" in row]
        save_json(args.out / "results.json", {"source": "deterministic loopback" if args.fixture_service else "OpenCode endpoint",
                  "model": model, "comparison": args.compare, "comparison_metrics": summarize(comparison),
                  "metrics": summarize(rows), "cases": rows})


if __name__ == "__main__":
    main()
