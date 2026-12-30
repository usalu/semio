"""🥾️ Reads the joins the note guest checks only when it boots: every retained tool has one proof row, one publication contract
and one command arm, and every row carries the retained contract's numbers. Run from the workspace root; exit 1 on a finding."""
import re, sys, pathlib
E = pathlib.Path("✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
editor, retained, bridge = ((E / p).read_text(encoding="utf8") for p in ("🦀️.rs", "🧵️retained/🦀️.rs", "🎼️command-enum/🦀️.rs"))
ids = re.findall(r'"(\w+)"', re.search(r"NOTE_RETAINED_TOOL_IDS: &\[&str\] = &\[(.*?)\];", retained, re.S)[1])
rows = re.findall(r'"(\w+)" => semio_framework::ToolExecutionContract::resumable\(([^)]*)\)', editor)
published = re.findall(r'ArtifactToolPublicationContract \{ tool_id: "(\w+)"', retained)
constant = {name: value for name, value in re.findall(r"pub const (NOTE_\w+): usize = ([\d_]+);", retained)}
contract = re.search(r"fn note_contract\(\) -> ToolExecutionContract \{\s*ToolExecutionContract::resumable\(([^)]*)\)", retained)[1]
numbers = lambda text: [int(constant.get(part.strip().split("::")[-1], part.strip()).replace("_", "")) for part in text.split(",")]
bad = []
def same(name, found):
    if sorted(found) != sorted(ids): bad.append(f"{name}: missing {sorted(set(ids) - set(found))}, extra {sorted(set(found) - set(ids))}, twice {sorted({x for x in found if found.count(x) > 1})}")
same("proof rows", [name for name, _ in rows]); same("publication contracts", published)
bad += [f"{name}: {text} differs from {contract}" for name, text in rows if numbers(text) != numbers(contract)]
bad += [f"no command arm for {name}" for name in ids if f'"{name}"' not in bridge]
print("\n".join(bad) or f"{len(ids)} tools agree: {numbers(contract)}"); sys.exit(bool(bad))
