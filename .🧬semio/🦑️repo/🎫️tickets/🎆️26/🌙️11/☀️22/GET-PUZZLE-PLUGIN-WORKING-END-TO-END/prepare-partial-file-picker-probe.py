"""📥️ Prepare a generated-only probe for interruption after one accepted staged chunk."""
from pathlib import Path

generated = Path(__file__).resolve().parent / "🗑️generated"
source = generated / "editor-probe-partial-import-close-dec02.mjs"
output = generated / "editor-probe-partial-file-picker-dec02.mjs"
text = source.read_text()
before = "forcedSuccession && index + 1 === argumentsList.length, cancelMaterial ? 2 : 0"
after = "forcedSuccession && index + 1 === argumentsList.length, cancelMaterial && (!chunked || index === 1) ? 2 : 0"
assert text.count(before) == 1
text = text.replace(before, after)
before = 'console.error(`[DEBUG] Import chunk ${index + 1}/${argumentsList.length} admission ${JSON.stringify(admission)}`);'
after = 'if (chunked && cancelMaterial && index === 0) { assert3.equal(admission, null, "first file-picker chunk was accepted into staging"); console.error("[DEBUG] Staged first file-picker chunk before interruption"); }\n      ' + before
assert text.count(before) == 1
text = text.replace(before, after)
output.write_text(text)
print(output)
