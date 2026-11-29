#!/usr/bin/env python3
"""Compare Rune-assisted and plain prompts using the configured OpenCode v2 service."""

import argparse
import base64
import json
import os
import statistics
import subprocess
import tempfile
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
        query = "order=asc&limit=100"
        while True:
            page = self.call("GET", f"/api/session/{session}/message?{query}")
            seen.extend(page["data"])
            cursor = (page.get("cursor") or {}).get("next")
            if not cursor:
                break
            query = urllib.parse.urlencode({"cursor": cursor, "limit": 100})
            if len(seen) >= 1000:
                raise ValueError("evaluation turn exceeded 1,000 messages")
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
            raise ValueError("provider returned no assistant text")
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


def render(binary, prompt, reply, dest):
    fixture = read_json(REPO / "apps/desktop/assets/fixture.json")
    sid = fixture["open"]
    fixture.update({"messages": {sid: [
        {"id": "msg_zzruneeval0", "type": "user", "text": prompt, "time": {"created": 1}},
        {"id": "msg_zzruneeval1", "type": "assistant", "agent": "build", "finish": "stop",
         "content": [{"type": "text", "text": reply}], "time": {"created": 2, "completed": 3}},
    ]}, "running": [], "requests": [], "stream": {}})
    with tempfile.TemporaryDirectory(prefix="rune-evaluation-") as scratch:
        path = Path(scratch) / "run.json"
        save_json(path, fixture)
        subprocess.run([binary, "--fixture", path, "--scene", "session", "--size", "1360x1040", "--scale", "1",
                        "--fps", "30", "--at", "1.0", "--tree", dest], check=True, timeout=90,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    elements = read_json(dest)["elements"]
    wrappers = {element["path"] for element in elements
                if (element.get("key") or "").startswith("ui-live-")}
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
    renderable = [r for r in valid if r["rendered"] is not None]
    reviewed = [r for r in ui if r.get("interaction_grade") is not None]
    plain = [r for r in completed if r["expected"] == "text"]
    repaired = [r for r in ui if r.get("recovery_valid") is not None]
    tokens = [r["output_tokens"] - r["baseline_tokens"] for r in completed
              if r["output_tokens"] is not None and r["baseline_tokens"] is not None]
    def rate(items, predicate):
        return {"passed": sum(bool(predicate(item)) for item in items), "total": len(items)}
    return {
        "completed": len(completed), "attempted": len(rows),
        "valid_protocol": rate(ui, lambda r: r["protocol_valid"]),
        "successful_native_render": rate(renderable, lambda r: r["rendered"] == len(r["surfaces"])),
        "functional_interaction": rate(reviewed, lambda r: r["interaction_grade"]),
        "appropriate_selection": rate(completed, lambda r: r["expected"] == "either" or (bool(r["surfaces"]) if r["expected"] == "ui" else not any_ui(r))),
        "unnecessary_ui": rate(plain, any_ui),
        "recovery": rate(repaired, lambda r: r["recovery_valid"]),
        "mean_output_token_overhead": statistics.mean(tokens) if tokens else None,
        "token_pairs": len(tokens),
    }


def any_ui(row):
    return bool(row["surfaces"] or row.get("legacy_fences"))


def protocol_valid(surfaces):
    return bool(surfaces and len(surfaces) <= 6 and all(item["error"] is None for item in surfaces))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=REPO / "target/debug/opencode-desktop")
    parser.add_argument("--server", default="http://127.0.0.1:4096")
    parser.add_argument("--model", help="provider/model as configured in the OpenCode service")
    parser.add_argument("--agent", default="build")
    parser.add_argument("--directory", type=Path, default=REPO)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--limit", type=int)
    parser.add_argument("--case", choices=[row["id"] for row in read_json(HERE / "prompts.json")])
    parser.add_argument("--timeout", type=int, default=180)
    parser.add_argument("--skip-baseline", action="store_true")
    parser.add_argument("--render", action="store_true", help="verify candidate surfaces with Rune's native fixture renderer")
    parser.add_argument("--grades", type=Path, help="JSON object mapping case ID to a boolean reviewer grade")
    parser.add_argument("--replay", type=Path, help="validate and render a saved reply without contacting a provider")
    parser.add_argument("--report", type=Path, help="re-score saved results with grades without contacting a provider")
    args = parser.parse_args()
    grades = read_json(args.grades) if args.grades else {}
    if not isinstance(grades, dict) or any(type(value) is not bool for value in grades.values()):
        parser.error("--grades must contain a JSON object with boolean values")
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
            row["interaction_grade"] = grades.get(row["id"], row.get("interaction_grade"))
        save_json(args.out / "results.json", {**prior, "metrics": summarize(rows), "cases": rows})
        return
    if not args.model or "/" not in args.model:
        parser.error("specify --model provider/model")
    provider, model_id = args.model.split("/", 1)
    model = {"providerID": provider, "id": model_id}
    client = OpenCode(args.server, args.timeout)
    binary = args.binary.resolve()
    hint = cli(binary, ["--ui-skill", "hint"])
    cases = [row for row in read_json(HERE / "prompts.json") if not args.case or row["id"] == args.case][:args.limit]
    rows = []
    for case_number, case in enumerate(cases):
        prompt = case["prompt"]
        name = case["id"]
        row = {**case, "output_tokens": None, "baseline_tokens": None, "rendered": None,
               "interaction_grade": grades.get(name)}
        print(name, flush=True)
        def run_variant(assisted):
            variant = "rune" if assisted else "baseline"
            session = client.session(f"Rune evaluation {name} {variant}", args.directory.resolve(), model, args.agent)
            text = f"<rune-capability>\n{hint}</rune-capability>\n\n{prompt}" if assisted else prompt
            reply, tokens = client.turn(session, prompt, text)
            (args.out / f"{name}.{variant}.md").write_text(reply, encoding="utf-8")
            return session, reply, tokens
        try:
            # Alternate order to reduce the effect of provider load drift on paired results.
            if not args.skip_baseline and case_number % 2:
                _, _, row["baseline_tokens"] = run_variant(False)
            session, response, row["output_tokens"] = run_variant(True)
            row.update(inspect(binary, response))
            row["protocol_valid"] = protocol_valid(row["surfaces"])
            if args.render and row["protocol_valid"]:
                try:
                    row["rendered"] = render(binary, prompt, fixture_surfaces(response, row["surfaces"]), args.out / f"{name}.tree.json")
                except (ValueError, OSError, subprocess.SubprocessError) as error:
                    row["rendered"] = 0
                    row["render_error"] = type(error).__name__
            if row["surfaces"] and not row["protocol_valid"]:
                # Do not copy rejected source or arbitrary diagnostics back into the repair prompt.
                row["recovery_valid"] = False
                locations = ", ".join(str(s["line"]) for s in row["surfaces"] if s["error"])
                repair = (f"Please regenerate a complete valid Rune interactive reply. The previous fence was rejected"
                          f" at lines {locations or 'with too many surfaces'}. Use one closed fence and the rune-ui reference.")
                repaired, row["recovery_tokens"] = client.turn(session, repair, repair)
                (args.out / f"{name}.repair.md").write_text(repaired, encoding="utf-8")
                row["recovery_valid"] = protocol_valid(inspect(binary, repaired)["surfaces"])
            if not args.skip_baseline and not case_number % 2:
                _, _, row["baseline_tokens"] = run_variant(False)
        except (ValueError, KeyError, StopIteration, TypeError, OSError, subprocess.SubprocessError) as error:
            key = "auxiliary_error" if "surfaces" in row else "error"
            row[key] = f"{type(error).__name__}: {error}"
        rows.append(row)
        save_json(args.out / "results.json", {"source": "live OpenCode provider", "model": model,
                  "metrics": summarize(rows), "cases": rows})


if __name__ == "__main__":
    main()
