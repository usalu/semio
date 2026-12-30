"""🧵️ Exact single-occurrence text replacement shared by the staged and live edits."""
from pathlib import Path


def swap(text, old, new, label=""):
    count = text.count(old)
    if count != 1:
        raise SystemExit(f"{label}: expected one occurrence, found {count}: {old[:100]!r}")
    return text.replace(old, new)


def edit(path, *pairs):
    path = Path(path)
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        text = swap(text, old, new, path.name)
    path.write_text(text, encoding="utf-8")
