import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const editor = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/";
const paths = ["📄️document/🦀️.rs", "🖼️page/🧭️navigation/🦀️.rs", "📄️document/🚨️faults/🦀️.rs"];
const [document, navigation, faults] = paths.map(file => readFileSync(editor + file, "utf8"));

test("every mounted attachment action uses one exact identity lookup", () => {
  assert.match(document, /fn find_embedded_file/);
  assert.match(document, /pub fn require_embedded_file/);
  assert.match(document, /remove_embedded_file[^]*?require_embedded_file\(snapshot, id\)/);
  assert.match(document, /let previous = find_embedded_file\(snapshot, id\)\?/);
  for (const action of ["attachment_download", "describe_attachment"]) {
    assert.match(navigation, new RegExp("pub fn " + action + "[^}]+require_embedded_file\\(snapshot, id\\)\\?"));
  }
  for (const [code, en, de] of [
    ["attachment.missing", "This attachment is no longer available.", "Dieser Anhang ist nicht mehr verfügbar."],
    ["attachment.ambiguous", "Several embedded files share this attachment ID.", "Mehrere eingebettete Dateien haben dieselbe Anhangs-ID."],
  ]) {
    assert.ok(faults.includes("stdio.pdf." + code));
    assert.ok(faults.includes(en));
    assert.ok(faults.includes(de));
  }
});
