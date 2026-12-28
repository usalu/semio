"""🧾️ Prepare the guarded document replacement candidate."""
from pathlib import Path
from difflib import unified_diff

root = Path.cwd()
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🪝️shell/🟦️.tsx")
original = (root / source).read_text()
after = original

def replace(before, new):
    """✂️ Require a unique current source anchor."""
    global after
    if after.count(before) != 1:
        raise ValueError("Document-library source changed")
    after = after.replace(before, new, 1)

replace("  let newClaim = false;\n  const bound = host, { store } = await browserSession();", "  let newClaim = false;\n  let restore: (() => Promise<void>) | undefined;\n  const bound = host, { store } = await browserSession();")
replace("          claimed = id;\n          if (forced !== undefined)", "          claimed = id;\n          if (id === bound.activeKey?.()) {\n            if (!bound.beforeReplace) throw new Error(\"browser-document.replacement-unavailable\");\n            restore = await bound.beforeReplace(task.signal);\n            task.signal.throwIfAborted();\n          }\n          if (forced !== undefined)")
replace("      shown(activeId, document);", "      restore = undefined;\n      shown(activeId, document);")
replace("    if (claimed !== null && newClaim) tab?.release(claimed);\n    if (claimed !== null && !signal.aborted", "    if (claimed !== null && newClaim) tab?.release(claimed);\n    if (restore !== undefined) {\n      try { await restore(); } catch (failure) { throw new AggregateError([error, failure], \"browser-document.rollback-failed\"); }\n    }\n    if (claimed !== null && !signal.aborted")
output = Path(__file__).parent / "🗑️generated/📄️browser-replacement.patch"
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text("".join(unified_diff(original.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=f"a/{source}", tofile=f"b/{source}")))
print(output)
