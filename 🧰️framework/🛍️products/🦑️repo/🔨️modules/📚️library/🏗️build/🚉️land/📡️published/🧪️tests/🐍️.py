"""🐍️ Judges the publication fixtures independently of the TypeScript verdict and prints one verdict per case."""
import json
import pathlib
import sys


def shared(path, gitignore):
    parts = path.split("/")
    ignored = [line.strip().strip("/") for line in gitignore.splitlines() if line.strip()]
    return ".cache" not in parts and not any(part in ignored for part in parts)


def judge(case):
    published, pending = [], []
    for entry in case["entries"]:
        path = entry["path"]
        if entry["base"] == entry["after"] or not shared(path, case["gitignore"]):
            continue
        wanted = {entry["after"], case["live"].get(path)}
        sent = {None if event["operation"] == "delete" else event.get("sha256") for event in case["events"] if event["path"] == path}
        if wanted & sent:
            published.append(path)
        else:
            pending.append({"path": path, "reason": "held" if path in case["held"] else "unpublished"})
    return {"published": published, "pending": pending}


fixtures = pathlib.Path(__file__).parent.parent / "🧫️fixtures" / "🔣️.json"
sys.stdout.write(json.dumps([judge(case) for case in json.loads(fixtures.read_text(encoding="utf-8"))["cases"]]))
