import hashlib
import json
import re
from pathlib import Path

ticket = Path(__file__).resolve().parent
workspace = ticket.parents[6]
fixture = json.loads((ticket / "🧫️release-browser-dependencies.json").read_text())
sources = [
    "📦️browser-matrix-policy.mjs",
    "📦️release-browser-revision.mjs",
    "📦️site-evidence.mjs",
    "🐍️archive-5000.mjs",
    "🐍️browser-matrix.mjs",
    "🐍️cold-editor-transfer.mjs",
    "🐍️export-cancellation.mjs",
    "🐍️export-checks.mjs",
    "🐍️note-json-delivery.mjs",
    "🐍️note-title-crash-recovery.mjs",
    "🧫️paged-note-json.json",
    "🧫️release-browser-dependencies.json",
]
journeys = [file.name for file in ticket.iterdir() if re.fullmatch(r"🐍️journeys?(?:-.+)?\.mjs", file.name)]
entries = [("ticket:" + name, ticket / name) for name in sources + journeys + fixture["ticketFiles"]]
entries += [("workspace:" + name, workspace / name) for name in fixture["workspaceFiles"]]
inventory = [[name, hashlib.sha256(path.read_bytes()).hexdigest()] for name, path in sorted(entries)]
print(hashlib.sha256(json.dumps(inventory, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest())
