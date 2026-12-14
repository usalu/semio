"""🧾 Prepare review-only diffs against the current PDF journey harness."""
from pathlib import Path
import difflib

ticket = Path(__file__).parent
journey = ticket / "pdf-pane-journey.ts"
kit = ticket / "journey-kit.ts"
candidate = ticket / "details-journey-1735.ts"
kit_candidate = ticket / "🗑️generated/journey-kit-transfer-1750.ts"
original = journey.read_text()
begin = original.index("/** 🗂️ Sets the title of an untitled document")
end = original.index("/** 📤️ Export Document", begin)
details = candidate.read_text()
details = details[details.index("/** 🗂️ Edits an existing title"):].replace("export async function details(", "async function details(", 1)
updated = original[:begin] + details.rstrip() + "\n\n" + original[end:]
before_kit = kit.read_text()
proof_kit = kit_candidate.read_text()
start = '    let pressed = await press("insert-text");\n'
finish = "    const filled: string[] = [];\n"
old_start = before_kit.index(start, before_kit.index("  const insertText = async"))
old_end = before_kit.index(finish, old_start)
new_start = proof_kit.index('    const pageField = await field("insert-text", "page");\n', proof_kit.index("  const insertText = async"))
new_end = proof_kit.index(finish, new_start)
expected = start + '    if (await page.locator(await fieldSelector("insert-text", "page")).count() === 0) pressed = await press("insert-text");\n'
if before_kit[old_start:old_end] != expected:
    raise SystemExit("The shared insert-text helper changed; review its current implementation")
after_kit = before_kit[:old_start] + proof_kit[new_start:new_end] + before_kit[old_end:]
def diff(path, before, after):
    name = str(path.relative_to(ticket))
    return "".join(difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{name}", tofile=f"b/{name}"))
output = ticket / "details-canonical-review-1759.patch"
output.write_text(diff(journey, original, updated) + diff(kit, before_kit, after_kit))
print(output)
