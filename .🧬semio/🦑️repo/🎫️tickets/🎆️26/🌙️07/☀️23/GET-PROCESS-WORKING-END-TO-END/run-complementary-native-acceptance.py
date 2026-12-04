#!/usr/bin/env python3
"""🧪 Runs the native Process scopes outside the Process3D workspace and descriptor gates."""

import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
PLUGIN = Path("✏️s/🔌️plugins/🏭️process")
EXTENSIONS = PLUGIN / "🧩️extensions"
HUB = Path("🌎️hub/🧩️compositions/🏭️process/📦️packages/🦀️rust")
COMPANIONS = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions")
COMMAND = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
           "--", "test", "--locked", "--no-fail-fast"]
SCOPES = (
    ("bridge", PLUGIN / "🏭️bridge", ("--workspace",)),
    ("catalog", EXTENSIONS / "🧪️tests/🔬️catalog-json/📦️packages/🦀️rust", ("--workspace",)),
    ("typed-operations", COMPANIONS / "🍎️tests-01/📦️packages/🦀️rust", ("--lib", "typed_command_full_operation_tests")),
    ("media-custody", COMPANIONS / "🪙️tests-08-2/📦️packages/🦀️rust",
     ("--lib", "original_failed_media_decoded_source_same_cause_denials_and_full_paid_close")),
    ("hub-apps", HUB, ("-p", "semio-hub-process", "-p", "semio-hub-process-viewer-app",
                      "-p", "semio-hub-process-editor-app")),
    ("metal", EXTENSIONS / "🔩️metal", ("--workspace",)),
    ("wood", EXTENSIONS / "🪵️wood", ("--workspace",)),
    ("robotic", EXTENSIONS / "🤖️robotic", ("--workspace",)),
    ("concrete", EXTENSIONS / "🧱️concrete", ("--workspace",)),
)


def build_plan(root):
    plan = []
    for label, directory, selection in SCOPES:
        manifest = root / directory / "Cargo.toml"
        with manifest.open("rb") as file:
            tomllib.load(file)
        lock = next((path / "Cargo.lock" for path in (manifest.parent, *manifest.parent.parents)
                     if path.is_relative_to(root) and (path / "Cargo.lock").is_file()), None)
        if lock is None:
            raise ValueError(f"No workspace lock found for {label}")
        plan.append({"label": label, "manifest": manifest.relative_to(root).as_posix(),
                     "lock": lock.relative_to(root).as_posix(), "selection": list(selection)})
    return plan


def read_verdict(label, log, exit_code):
    sources = set(re.findall(r"(?im)source snapshot sha256:([a-f0-9]{12,64})", log))
    suites = Counter(re.findall(r"(?m)^test result: (ok|FAILED)\b", log))
    passed = sum(map(int, re.findall(r"(?m)^test result: ok\.\s+(\d+) passed;", log)))
    complete = exit_code == 0 and len(sources) == 1 and not suites["FAILED"] and suites["ok"] > 0
    return {"exit": exit_code, "sources": sorted(sources), "passed": passed, "successfulSuites": suites["ok"],
            "valid": complete and (label == "catalog" or passed > 0)}


def run(plan, tag):
    output = TICKET / "🗑️generated" / tag
    output.mkdir()
    (output / "owner.pid").write_text(f"{os.getpid()}\n", encoding="utf-8")
    (output / "plan.json").write_text(json.dumps(plan, ensure_ascii=False) + "\n", encoding="utf-8")
    environment = os.environ | {"SEMIO_LANGUAGE": "en", "RUST_MIN_STACK": "67108864", "RUST_TEST_THREADS": "1"}
    verdicts = {}
    for action in plan:
        label = action["label"]
        arguments = [*COMMAND, "--manifest-path", str(ROOT / action["manifest"]), *action["selection"]]
        log = output / f"{label}.log"
        with log.open("xb") as file:
            result = subprocess.run(arguments, cwd=ROOT, env=environment, stdout=file, stderr=subprocess.STDOUT)
        verdicts[label] = read_verdict(label, log.read_text(encoding="utf-8", errors="replace"), result.returncode)
        (output / f"{label}.json").write_text(json.dumps(verdicts[label]) + "\n", encoding="utf-8")
    succeeded = len(verdicts) == len(plan) and all(receipt["valid"] for receipt in verdicts.values())
    (output / "status.json").write_text(json.dumps({"valid": succeeded, "scopes": verdicts}) + "\n", encoding="utf-8")
    return 0 if succeeded else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--run-tag")
    parser.add_argument("--scope", action="append", choices=tuple(scope[0] for scope in SCOPES))
    args = parser.parse_args()
    plan = build_plan(args.root.resolve())
    if args.scope:
        if len(set(args.scope)) != len(args.scope):
            parser.error("Choose each scope once")
        plan = [action for action in plan if action["label"] in args.scope]
    if not args.run_tag:
        print(json.dumps(plan, ensure_ascii=False))
        return 0
    if args.root.resolve() != ROOT or not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,40}", args.run_tag):
        parser.error("Use a new portable run tag and the normal repo entry point")
    return run(plan, args.run_tag)


if __name__ == "__main__":
    raise SystemExit(main())
