"""🔏️ Makes `history-unreadable` a neutral finding in the staged trust rule."""
import pathlib, sys
root = pathlib.Path(sys.argv[1]) / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
def edit(name, *pairs):
    path = root / name
    text = path.read_text()
    for old, new, times in pairs:
        assert text.count(old) == times, (name, old, text.count(old))
        text = text.replace(old, new)
    path.write_text(text)
edit("🔏️trust/🟦️.ts", ('"stale-base-write"])', '"stale-base-write","history-unreadable"])', 1), ("say nothing about whether this tree matches the manifest), skipped", "say nothing about whether this tree matches the manifest), own files that wait for an unreadable git history (`history-unreadable`), skipped", 1))
edit("🔏️trust/🦀️.rs", ("[&str; 12]", "[&str; 13]", 1), ('"stale-put-held", "stale-base-write"]', '"stale-put-held", "stale-base-write", "history-unreadable"]', 1))
edit("🔏️trust/🧪️tests/🧫️fixtures/🔣️.json", ('''   "key": "stale-base-write:g1-m16",
   "class": "neutral"
  },
''', '''   "key": "stale-base-write:g1-m16",
   "class": "neutral"
  },
  {
   "name": "own files wait for a git history that cannot be read",
   "key": "history-unreadable",
   "class": "neutral"
  },
''', 1))
edit("🔁️replica/🟦️.ts", ('"blocked:history-unreadable"', '"history-unreadable"', 3))
edit("🔏️trust/🧪️tests/🐍️.py", ('"stale-base-write")', '"stale-base-write","history-unreadable")', 1))
