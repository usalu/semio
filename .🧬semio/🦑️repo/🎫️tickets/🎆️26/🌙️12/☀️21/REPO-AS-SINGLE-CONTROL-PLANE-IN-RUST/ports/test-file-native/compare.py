"""⚖️ Runs real Rust test files on the present TypeScript route and on the native route and compares exit code, counts and time.

The present route is the native one declining: an explicit `SEMIO_SOURCE_SNAPSHOT_MODE=on` is what today's default does.
Usage: python3 -I compare.py [--warm] [--repo PATH] [file.rs ...]; the missing-file cases of binary-cases.json run first.
"""
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE
while not (ROOT / "🧰️framework").is_dir():
    ROOT = ROOT.parent
FILES = [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔡️js-regex/🧪️tests/🦀️.rs",
    "🧰️framework/🔨️modules/🏃️process/🔖️identity/🧪️tests/⚓️boot-anchor/🦀️.rs",
    "🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧪️tests/🔎️process-lookup/🦀️.rs",
]
ROUTES = {"old": {"SEMIO_SOURCE_SNAPSHOT_MODE": "on"}, "new": {}}
SERVED = "[test-file] native run"


def run(repo, words, extra, verdict=None):
    env = {key: value for key, value in os.environ.items() if key != "SEMIO_SOURCE_SNAPSHOT_MODE"}
    env |= {"SEMIO_REPO_SELF_REINSTALL": "off", "CARGO_NET_OFFLINE": "true", "SEMIO_TEST_FILE_OFFLOAD": "never", **extra}
    if verdict:
        env["SEMIO_TEST_FILE_RESULT"] = str(verdict)
    began = time.monotonic()
    done = subprocess.run([repo, *words], cwd=ROOT, env=env, capture_output=True, text=True, errors="replace", timeout=1800)
    return done, round(time.monotonic() - began, 1)


def counts(path):
    try:
        row = json.loads(path.read_text(encoding="utf-8"))["files"][0]
    except (OSError, ValueError, KeyError, IndexError):
        return None
    return {key: row.get(key) for key in ("status", "pass", "fail")}


def main() -> int:
    words = sys.argv[1:]
    repo = words[words.index("--repo") + 1] if "--repo" in words else "repo"
    named = [word for index, word in enumerate(words) if not word.startswith("--") and (index == 0 or words[index - 1] != "--repo")]
    wrong = []
    for case in json.loads((HERE / "binary-cases.json").read_text(encoding="utf-8"))["cases"]:
        done, seconds = run(repo, [f"--language={case['language']}", "test-file", "--", case["file"]], {})
        ok = done.returncode == case["exit"] and case["says"] in done.stderr
        print(f"{'ok ' if ok else 'NOT'} {case['name']}: exit {done.returncode}, {seconds} s")
        if not ok:
            wrong.append(case["name"])
            print(done.stderr[-800:])
    rows = []
    with tempfile.TemporaryDirectory() as scratch:
        for index, file in enumerate(named or FILES):
            row = {"file": file}
            for route, extra in ROUTES.items():
                arguments = ["--language=en", "test-file", "--json", "--", file]
                if "--warm" in words:
                    run(repo, arguments, extra)
                verdict = pathlib.Path(scratch) / f"{index}-{route}.json"
                done, seconds = run(repo, arguments, extra, verdict)
                row[route] = {"exit": done.returncode, "counts": counts(verdict), "seconds": seconds, "native": SERVED in done.stderr}
            old, new = row["old"], row["new"]
            row["same"] = old["exit"] == new["exit"] and old["counts"] == new["counts"] and new["native"] and not old["native"]
            row["savedSeconds"] = round(old["seconds"] - new["seconds"], 1)
            print(json.dumps(row, ensure_ascii=False))
            rows.append(row)
    wrong += [row["file"] for row in rows if not row["same"]]
    print(json.dumps({"compared": len(rows), "different": len(wrong), "savedSeconds": [row["savedSeconds"] for row in rows]}))
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
