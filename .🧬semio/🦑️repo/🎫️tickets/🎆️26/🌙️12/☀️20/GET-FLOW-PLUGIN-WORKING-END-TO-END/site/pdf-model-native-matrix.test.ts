import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const root = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model";
const fixture = JSON.parse(readFileSync(new URL("./pdf-model-native-matrix.json", import.meta.url), "utf8")) as { width: number; identity: number[] };

test("PDF font and matrix defaults preserve native bounded representations", () => {
  const font = readFileSync(root + "/🔤️font-model/🦀️.rs", "utf8");
  const object = readFileSync(root + "/🔗️object-model/🦀️.rs", "utf8");
  expect(font).toContain("const fn default_width() -> f64");
  expect(object).toContain("pub type PdfMatrix = [f64; 6]");
  expect(object).toContain("PDF_IDENTITY_MATRIX: PdfMatrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]");
  for (const owner of ["🌈️colour-and-graphics-state", "🖼️xobjects"]) {
    const source = readFileSync(root + "/" + owner + "/🦀️.rs", "utf8");
    expect(source).toContain("pub matrix: [f64; 6]");
    expect(source).toContain("const fn identity() -> PdfMatrix");
  }
  const db = new Database(":memory:");
  expect((db.query("select ?1 as width").get(fixture.width) as {width:number}).width).toBe(1000);
  const transformed = db.query("select ?1 * ?2 + ?3 * ?4 + ?5 as x, ?6 * ?2 + ?7 * ?4 + ?8 as y").get(...[fixture.identity[0],3,fixture.identity[2],4,fixture.identity[4],fixture.identity[1],fixture.identity[3],fixture.identity[5]]) as {x:number;y:number};
  expect(transformed).toEqual({ x: 3, y: 4 });
  db.close();
});
