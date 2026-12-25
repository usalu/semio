"""🧮️ Names every command, mutation, panel, inference, export and import folder of the BIM model that an earlier source tree has and a later one lacks; to be run before a tree is sealed for a component.
usage: python3 -I feature-loss-check.py EARLIER_TREE LATER_TREE ; exit 1 when something is missing. A moved or replaced item is reported too and has to be explained; explained so far: cursor* and 🧭️cursor-keys (the host's own keyboard cursor, keyboard-cursor-1223.md), 🧾️json (now ⚠️diagnostics)."""
import os, re, sys
MODEL = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
FOLDERS = ("✏️editor", "✏️editor/🎮️commands", "✏️editor/🧵️gestures", "✏️editor/📌️panels", "✏️editor/🎭️modes/✏️edit/🪟️windows", "🧬️schema/💡️inferences", "🧬️schema/🧬️mutations", "🚪️io/📤️export", "🚪️io/📥️import")
earlier, later = (os.path.join(os.path.expanduser(tree), MODEL) for tree in sys.argv[1:3])
def commands(root):
    return {(part, name) for part in ("✏️editor", "👁️viewer") if os.path.exists(f"{root}/{part}/🦀️.rs") for name in re.findall(r'"([a-zA-Z0-9]+)" as "[a-z0-9-]+"', open(f"{root}/{part}/🦀️.rs", encoding="utf-8").read())}
def folders(root, sub):
    return {name for name in os.listdir(f"{root}/{sub}") if os.path.isdir(f"{root}/{sub}/{name}")} if os.path.isdir(f"{root}/{sub}") else set()
lost = [f"command {part} {name}" for part, name in sorted(commands(earlier) - commands(later))]
lost += [f"folder {sub}/{name}" for sub in FOLDERS for name in sorted(folders(earlier, sub) - folders(later, sub))]
print(f"{len(commands(earlier))} commands before, {len(commands(later))} after, {len(lost)} missing"); print("\n".join(lost)); sys.exit(1 if lost else 0)
