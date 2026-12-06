#!/usr/bin/env python3
"""Exercise version-two document replacement through the actual Rune timeline."""

import argparse
import copy
import hashlib
import json
import os
import subprocess
from pathlib import Path

from desktop import RUNE, find, key, tap, visible


def address(session, message, source, origin="sidecar"):
    """Match the desktop host's length-prefixed SHA-256 identity for this fixture."""
    digest = hashlib.sha256()
    for field in (origin, session, f"t-{message}-0"):
        value = field.encode()
        digest.update(len(value).to_bytes(8, "big"))
        digest.update(value)
    digest.update((3).to_bytes(8, "big"))
    digest.update(hashlib.sha256(source.encode()).digest())
    return tokens(digest)


def tokens(digest):
    output = {}
    for label in ("surface", "revision"):
        part = digest.copy()
        part.update(label.encode())
        output[label] = part.hexdigest()[:32]
    return output


def document(title, maximum, initial, replacement=None):
    value = {"version": 2, "state": [{"id": "rate", "initial": initial}],
             "root": {"component": "section", "id": "model", "label": title, "children": [
                 {"component": "slider", "id": "rate", "label": "Rate", "state": "rate",
                  "min": 0, "max": maximum, "step": 1},
                 {"component": "text", "id": "readout", "role": "metric",
                  "value": {"op": "call", "function": "concat", "args": [
                      {"op": "literal", "value": "Selected rate: "},
                      {"op": "call", "function": "fixed", "args": [
                          {"op": "state", "name": "rate"}, {"op": "literal", "value": 0}]}]}},
             ]}}
    if replacement:
        value["replace"] = {**replacement, "migrate": [{"from": "rate", "to": "rate"}]}
    return json.dumps(value, separators=(",", ":")) + "\n"


def fenced(title, source):
    return f"{title}\n\n```ui-live\n{source}```\n"


def user(message, text, at):
    return {"id": message, "type": "user", "text": text, "time": {"created": at}}


def assistant(message, text, at):
    return {"id": message, "type": "assistant", "agent": "build", "finish": "stop",
            "content": [{"type": "text", "text": text}], "time": {"created": at, "completed": at + 1}}


def event(at, kind, session, message, **data):
    return {"t": at, "type": kind, "data": {"sessionID": session, "assistantMessageID": message, **data}}


def run(binary, out):
    base = json.loads((RUNE / "apps/desktop/assets/fixture.json").read_text())
    session = base["open"]
    first = "msg_zzphase3a"
    second = "msg_zzphase3b"
    before = document("Initial explorer", 10, 2)
    ref = address(session, first, before)
    after = document("Expanded explorer", 12, 3, ref)
    reply = fenced("A valid replacement follows.", after)
    original = [user("msg_zzphase30", "Show an adjustable rate", 1),
                assistant(first, fenced("Here is the explorer.", before), 2)]
    followup = user("msg_zzphase31", "Expand the range", 4)
    base.update(messages={session: original + [followup]}, running=[], requests={},
                stream={"session":session, "events":[
                    event(0.85, "session.execution.started", session, second),
                    event(0.85, "session.step.started", session, second, agent="build"),
                    event(0.86, "session.text.started", session, second, ordinal=0),
                    event(0.95, "session.text.delta", session, second, ordinal=0, delta=reply[:-4]),
                    event(1.45, "session.text.ended", session, second, ordinal=0, text=reply),
                    event(1.5, "session.step.ended", session, second, finish="stop", cost=0),
                    event(1.55, "session.execution.succeeded", session, second),
                ]})
    final = copy.deepcopy(base)
    final.update(messages={session: original + [followup, assistant(second, reply, 5)]}, stream={})

    def capture(name, fixture, at, events=(), saved=False, snap=False):
        source = out / f"{name}.json"
        source.write_text(json.dumps(fixture))
        tree = out / f"{name}.tree.json"
        scene = "genui-live-restart" if saved else "streaming" if fixture["stream"] else "session"
        args = [binary, "--fixture", source, "--scene", scene, "--size", "1360x1040", "--scale", "1",
                "--fps", "30", "--at", str(at), "--tree", tree]
        if snap:
            args += ["--snap", out / f"{name}.png"]
        if events:
            path = out / f"{name}.input.json"
            path.write_text(json.dumps({"events": events}))
            args += ["--script", path]
        env = dict(os.environ)
        if saved:
            env["RUNE_DIRS_ROOT"] = str(out / "isolated-profile")
            args += ["--harness-writes"]
        result = subprocess.run(args, text=True, capture_output=True, timeout=120, env=env, cwd=RUNE)
        if result.returncode:
            raise RuntimeError(result.stderr)
        return json.loads(tree.read_text())

    slide = [tap(0.45, "rate-range"), key(0.6, "End")]
    pending = capture("revision-pending", base, 1.15, slide)
    visible(pending, "Preparing interactive UI", "Selected rate: 10")
    assert visible_slider_count(pending) == 1
    accepted = capture("revision-accepted", base, 2.2, slide, snap=True)
    visible(accepted, "Expanded explorer", "Selected rate: 10", "updated interactive surface appears later")
    assert visible_slider_count(accepted) == 1
    print("Native streamed replacement preserved the edited value and retired its predecessor", flush=True)

    stale = copy.deepcopy(final)
    stale["messages"][session].append(assistant("msg_zzphase3c", fenced(
        "An out-of-date attempt.", document("Stale explorer", 9, 2, ref)), 7))
    rejected = capture("revision-stale", stale, 1.0)
    visible(rejected, "Expanded explorer", "revision was rejected")
    assert visible_slider_count(rejected) == 1
    assert find(rejected, "rate-range")["role"] == "slider"
    print("Native stale replacement left the current controls usable", flush=True)

    undo = capture("revision-undo", final, 1.4, [*slide, tap(1.0, "undo-edit")])
    visible(undo, "Selected rate: 6")
    saved = capture("revision-save", final, 1.5, [*slide, tap(1.0, "save-settings")], saved=True)
    visible(saved, "Selected rate: 12", "Update saved settings")
    restored = capture("revision-restarted", final, 1.2, saved=True, snap=True)
    visible(restored, "Selected rate: 12", "Forget saved settings")
    capture("revision-forget", final, 1.3, [tap(0.6, "forget-settings")], saved=True)
    forgotten = capture("revision-forgotten", final, 1.2, saved=True)
    visible(forgotten, "Selected rate: 2", "Save settings")
    print("Native local undo, explicit save, restart restoration, and forgetting settings passed", flush=True)


def visible_slider_count(tree):
    return sum(e.get("key") == "rate-range" and e.get("role") == "slider" and "ui-live-" in e["path"]
               for e in tree["elements"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=RUNE / "target/debug/opencode-desktop")
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    run(args.binary.resolve(), args.out.resolve())


if __name__ == "__main__":
    main()
