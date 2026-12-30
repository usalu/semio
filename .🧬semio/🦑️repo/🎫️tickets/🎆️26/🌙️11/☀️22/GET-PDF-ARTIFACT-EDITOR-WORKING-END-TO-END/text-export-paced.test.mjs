import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const file = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📤️export/🦀️.rs", import.meta.url);
const source = readFileSync(file, "utf8");

test("retained text output yields between ordered pages and keeps the normal file shape", () => {
  const exportWorker = source.split("impl<A: ArtifactApp<Snapshot = PdfSnapshot>> ArtifactCommandWork<A> for ExportWork<A>")[1].split("pub struct ImageSaveWork")[0];
  assert.ok(exportWorker.indexOf("cx.is_cancelled()") < exportWorker.indexOf("self.text.as_mut()"));
  assert.match(exportWorker, /text\.advance\(snapshot, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES\)/);
  assert.match(exportWorker, /Progress \{ stage: "export-text", preview: b"" \}/);
  const accumulator = source.split("impl TextExport {")[1].split("pub struct ExportWork")[0];
  assert.match(accumulator, /self\.pages\.next\(\)/);
  assert.match(accumulator, /self\.body\.push\('\\u\{c\}'\)/);
  assert.match(accumulator, /mime_type: "text\/plain"/);
  assert.match(accumulator, /additional > maximum\.saturating_sub\(self\.body\.len\(\)\)/);
  const fallback = source.split("pub fn export_files")[1].split("pub fn export_effects")[0];
  assert.match(fallback, /if pages\.is_empty\(\) \{ \(0\.\.snapshot\.pages\.len\(\)\)\.collect\(\) \} else \{ pages\.to_vec\(\) \}/);
  assert.match(fallback, /TextExport::new\(chosen\)/);
});
