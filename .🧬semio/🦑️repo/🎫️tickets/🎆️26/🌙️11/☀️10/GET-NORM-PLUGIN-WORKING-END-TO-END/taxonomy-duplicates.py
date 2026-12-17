from collections import defaultdict
from pathlib import Path
import re

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts")
for path in root.glob("*/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧭️edit-rules/**/🦀️.rs"):
    rules = defaultdict(list)
    for kind, name, target in re.findall(r'(SetFieldRule|InsertItemRule|RemoveItemRule|IdRemoval)\s*\{\s*path:\s*"([^"]*)",\s*kind:\s*"([^"]*)"', path.read_text()):
        rules[target].append((kind, name))
    for kind, edits in rules.items():
        if len(edits) > 1:
            print(path, kind, edits)
