import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { join } from "node:path";

test("thumbnail selection fixture names an admitted page object", async () => {
  const page = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page";
  const fixture = await Bun.file(join(page, "🧪️tests/🔬️unit/📋️thumbnail-selection.json")).json();
  const db = new Database(":memory:");
  try {
    const result = db.query("select ?1 = 'pdf.thumbnails' and ?2 = 'objects' and ?3 = 'object' and ?4 = 'p0:paper' as admitted").get(fixture.window, fixture.domain, fixture.granularity, fixture.target) as { admitted: number };
    expect(result.admitted).toBe(1);
    expect(fixture.editors).toEqual(["base", "pdf17a"]);
  } finally { db.close(); }
});
