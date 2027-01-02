"""🧵️ Verify staged Draw file-lifecycle patches against their exact live or staged bases."""
from pathlib import Path
import hashlib
import json
import re

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
base_overlay = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/webp-model-fresh") / "tree"
stack = (
    "svg-webp-native-staged.patch",
    "svg-webp-close-staged.patch",
    "svg-clipboard-close-staged.patch",
    "svg-import-command-close-staged.patch",
    "draw-natural-stream-close-staged.patch",
    "svg-natural-stream-close-staged.patch",
    "svg-natural-collect-close-staged.patch",
    "draw-document-census-prerequisite-staged.patch",
    "natural-stream-admission-staged.patch",
)
header = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")
materialized = {}
baselines = {}

for filename in stack:
    lines = (ticket / filename).read_text().splitlines(keepends=True)
    at = 0
    while at < len(lines):
        assert lines[at].startswith("--- "), (filename, at)
        old = lines[at][4:].rstrip("\n")
        assert lines[at+1].startswith("+++ b/"), (filename, at)
        name = lines[at+1][6:].rstrip("\n")
        path = Path(name)
        assert not path.is_absolute() and ".." not in path.parts
        if name not in materialized:
            if old == "/dev/null":
                origin, initial = "new", []
            else:
                assert old == "a/" + name, (filename, old, name)
                origin = base_overlay / path if (base_overlay / path).is_file() else path
                initial = origin.read_text().splitlines(keepends=True)
            baselines[name] = {"origin": str(origin), "sha256": hashlib.sha256("".join(initial).encode()).hexdigest()}
            materialized[name] = initial

        prior = materialized[name]
        output, used = [], 0
        at += 2
        while at < len(lines) and lines[at].startswith("@@ "):
            match = header.match(lines[at])
            assert match, (filename, at)
            old_line, old_count, new_line, new_count = (int(value) if value is not None else 1 for value in match.groups())
            begin = old_line - 1 if old_count else old_line
            assert begin >= used, (filename, name, begin, used)
            output.extend(prior[used:begin])
            existing, changed = [], []
            at += 1
            while at < len(lines) and not lines[at].startswith(("@@ ", "--- ")):
                line = lines[at]
                assert line[0] in " +-", (filename, at)
                if line[0] != "+":
                    existing.append(line[1:])
                if line[0] != "-":
                    changed.append(line[1:])
                at += 1
            assert len(existing) == old_count and len(changed) == new_count, (filename, name, old_line)
            assert prior[begin:begin + old_count] == existing, (filename, name, old_line)
            output.extend(changed)
            used = begin + old_count
        output.extend(prior[used:])
        materialized[name] = output

inventory = []
for index, (name, lines) in enumerate(materialized.items()):
    suffix = Path(name).suffix
    output = generated / f"svg-close-assembled-{index:02d}{suffix}"
    content = "".join(lines).encode()
    output.write_bytes(content)
    inventory.append({"path": name, "original": baselines[name], "generated": output.name, "sha256": hashlib.sha256(content).hexdigest()})
(generated / "svg-close-assembly.json").write_text(json.dumps(inventory, ensure_ascii=False, indent=2) + "\n")
print(f"{len(stack)} patches compose across {len(inventory)} exact source baselines")
