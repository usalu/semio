import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const [fixtures, frames, source] = process.argv.slice(2);
const [cases, golden, rust] = await Promise.all([Bun.file(fixtures).json(),Bun.file(frames).json(),Bun.file(source).text()]);
const records = golden.map(({bytes, preview}) => {
  let offset = 16;
  const bits = width => {
    let value = 0;
    for (let i=0; i<width; ++i, ++offset) value = value * 2 + ((bytes[offset >> 3] >> (7 - offset % 8)) & 1);
    return value;
  };
  assert.equal(bits(2),1);
  assert.equal(bits(8),49);
  const end = bits(8) + bits(8) * 256 + bits(8) * 65536 + bits(8) * 16777216;
  return {end,bytes:preview.length};
});
const sql = new Database(":memory:");
try {
  const oracle = sql.query("SELECT CASE WHEN ?1 < ?2 THEN 'outsideMain' WHEN ?3 = 0 THEN 'decoded' ELSE 'previewSkipped' END AS result, CASE WHEN ?1 < ?2 THEN ?2 - 8 * ?3 ELSE ?2 END AS cursor");
  for (const {sourceFrame,mainEnd,result,cursor} of cases) {
    const {end,bytes} = records[sourceFrame];
    assert.deepEqual(oracle.get(mainEnd,end,bytes),{result,cursor});
  }
} finally {
  sql.close();
}
console.log(cases.length+" SQLite preview boundary cases");
const guard = rust.indexOf("block preview exceeds its main stream");
const skip = rust.indexOf("data.skip_bits(preview_bits)");
assert.ok(guard>=0 && skip>guard,"the main-stream guard must precede consumption of the preview");
