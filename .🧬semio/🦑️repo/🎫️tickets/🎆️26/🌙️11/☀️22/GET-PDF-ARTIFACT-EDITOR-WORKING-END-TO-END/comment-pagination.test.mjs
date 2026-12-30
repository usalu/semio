import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const root = new URL("../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/", import.meta.url);
const read = (file) => readFileSync(new URL(file, root), "utf8");

test("comment navigation has a bounded transient address in both schemas", () => {
  for (const file of ["🫧️transient/🧬️schema/🔣️.json", "🫧️transient/🧬️schema/🧬️mutations/👁️set-view/🧬️schema/🔣️.json"]) {
    const schema = JSON.parse(read(file));
    assert.ok(schema.required.includes("commentOffset"));
    const { type, minimum, maximum } = schema.properties.commentOffset;
    assert.deepEqual({ type, minimum, maximum }, { type: ["integer", "null"], minimum: 0, maximum: 4294967295 });
  }
});

test("normal page turns reset paging and comment paging only dirties its own body", () => {
  assert.match(read("🖼️page/🔭️view/🦀️.rs"), /if next\.page != view\.page \{ next\.comment_offset = None; \}/);
  const work = read("🫧️transient/🧵️work/🦀️.rs");
  const publishing = work.slice(work.indexOf("if let ViewIntent::SetCommentOffset("), work.indexOf("let sheet = page::PageSheet::of(&page_model, &current);"));
  assert.match(publishing, /window_bodies: vec!\[page::COMMENTS_BODY_KEY.into\(\)\]/);
  assert.match(publishing, /PdfViewTransientMutation::SetView\(set_view\(&next\)\)/);
  assert.doesNotMatch(publishing, /presence|effects:/);
});
