"""🧬️ Type-generates the exact staged picker WIT package with the managed jco dependency."""

from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
schema = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema")
patch = (ticket / "🩹️picker-native-cohort-merged.patch").read_text().splitlines(keepends=True)
staged = {}
for index, header in enumerate(patch):
    if not header.startswith("+++ b/") or not header.rstrip().endswith(".wit"):
        continue
    path = Path(header[6:].strip())
    assert path.parent == schema and patch[index - 1] == f"--- a/{path}\n"
    original = path.read_text().splitlines(keepends=True)
    offset = 0
    result = []
    index += 1
    while index < len(patch) and patch[index].startswith("@@ "):
        bounds = re.match(r"@@ -(\d+)(?:,(\d+))? \+\d+(?:,\d+)? @@", patch[index])
        assert bounds is not None
        start = int(bounds[1]) - 1
        assert start >= offset
        result.extend(original[offset:start])
        offset = start
        index += 1
        while index < len(patch) and patch[index][0] in " +-" and not patch[index].startswith("--- "):
            line = patch[index]
            if line[0] != "+":
                assert original[offset] == line[1:], (path, offset + 1)
                offset += 1
            if line[0] != "-":
                result.append(line[1:])
            index += 1
    staged[path.name] = "".join(result + original[offset:])

assert set(staged) == {"📜️events.wit", "📜️reactor.wit"}
with TemporaryDirectory(prefix="picker-wit-", dir=ticket / "🗑️generated") as folder:
    temporary = Path(folder)
    for path in schema.glob("*.wit"):
        text = staged[path.name] if path.name in staged else path.read_text()
        (temporary / path.name).write_text(text, encoding="utf-8")
    subprocess.run(["repo", "tools", "exec", "--light", "node", "--",
                    str(ticket / "🧪️picker-wit-bindings.mjs"), str(schema.resolve()), str(temporary)], check=True)
