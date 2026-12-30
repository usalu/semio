"""🔂️ Reruns test files one `repo test-file` call at a time, so that nothing competes for memory, with a ledger that records the message of every red model unit: `python3 rerun-failed.py <quick|long>:<test folder>...`. Verdicts go to `🗑️generated/integration/summary.txt`.

@see ./integration.md — the integration steps
"""
import json, os, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
CATALOG = ROOT / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔣️.json"
published = {entry["id"] for entry in json.loads(CATALOG.read_text(encoding="utf-8"))["entries"]}
rows = json.loads((HERE / "assign.json").read_text(encoding="utf-8"))
environment = {
    **os.environ,
    "SEMIO_TEST_FILE_OFFLOAD": "never",
    "SEMIO_STAFFAGE_MODEL_ASSETS": ",".join(row["slug"] for row in rows if row["slug"] in published),
    "SEMIO_STAFFAGE_MODEL_LEDGER": str(HERE / "🗑️generated/integration/model-ledger.jsonl"),
}
for argument in sys.argv[1:]:
    level, name = argument.split(":", 1)
    subprocess.run([str(HERE / "run-suites.sh"), "rerun-" + name, level, name], env=environment, stdin=subprocess.DEVNULL)
    print(name, "done", flush=True)
