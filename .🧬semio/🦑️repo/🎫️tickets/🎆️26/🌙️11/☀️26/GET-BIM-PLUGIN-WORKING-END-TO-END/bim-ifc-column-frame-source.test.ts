import { test, expect } from "bun:test";
import Parser from "web-tree-sitter";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
const dir=join(import.meta.dirname,"🗑️generated","bim-ifc-column-frame-stage");
const sha=(v:Uint8Array)=>Bun.SHA256.hash(v,"hex");
const reviewBytes=await readFile(join(dir,"review.json"));
assert.equal(sha(reviewBytes),"c072277ebc81f77560939e63088e1024cf9f6236e7e16901b2b412e97caa6f67");
const rows=JSON.parse(reviewBytes.toString()).changes;
const source=await Promise.all(rows.map(async (row:any)=>{const b=await readFile(join(dir,row.after));assert.equal(sha(b),row.after);return b.toString()}));
const [reader,elements]=source;
assert.equal((reader.match(/let section = self.section\(&args\[0\]\)\?/g)??[]).length,1);
assert.ok(reader.includes("pub profile_frame: Rigid"));
assert.ok(reader.includes("IFCRECTANGLEPROFILEDEF\", \"IFCCIRCLEPROFILEDEF\", \"IFCISHAPEPROFILEDEF"));
const column=elements.split("fn column(i:")[1]!.split("fn beam(i:")[0]!;
assert.ok(column.includes("from_json_str::<Column>"));
assert.ok(column.includes("&body.profile_frame, body.direction, body.depth"));
assert.ok(column.includes("profile-holes-unsupported"));
assert.ok(column.includes("unsupported-column-frame"));
assert.ok(!column.includes("position: Point2 { x: to_building.origin[0]"));
assert.ok(elements.includes("solid.transformed_by(product)"));
assert.ok(elements.includes("profile.transformed_by(&solid)"));
assert.ok(elements.includes("frame.origin[2] - if vector[2] < 0.0 { depth } else { 0.0 }"));
console.log("Pinned reader and column source contracts verified");

test("staged column reader, importer and localized notes parse as Rust", async () => {
  await Parser.init();
  const parser = new Parser();
  try {
    parser.setLanguage(await Parser.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    const mapped = join(import.meta.dirname, "🗑️generated", "bim-ifc-column-mapped-body-stage");
    const latest = await readFile(join(mapped, "review.json"));
    expect(sha(latest)).toBe("3e4ca14e6a7d6076ed79c6df44308de1370eeda52606e26ea49838f1888097eb");
    const mappedRows = JSON.parse(latest.toString()).changes as typeof rows;
    const files = [...source.map((code, index) => ({ code, path: rows[index].path }))];
    for (const row of mappedRows) {
      const bytes = await readFile(join(mapped, row.after));
      expect(sha(bytes), row.path).toBe(row.after);
      files.push({ code: bytes.toString("utf8"), path: row.path });
    }
    for (const { code, path } of files) {
      const tree = parser.parse(code);
      try {
        expect(tree?.rootNode.hasError(), path).toBe(false);
      } finally { tree?.delete(); }
    }
  } finally { parser.delete(); }
});
