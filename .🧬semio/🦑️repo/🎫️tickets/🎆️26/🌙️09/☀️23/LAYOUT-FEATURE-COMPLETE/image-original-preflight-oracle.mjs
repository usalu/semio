/** 🖼️ Independently checks the Layout preflight Original-source decision with SQLite. */
import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import sharp from "sharp";

const [panel, flag, ...rest] = process.argv.slice(2);
assert.ok(panel && (flag === undefined || flag === "--native-source") && !rest.length);
const rows = JSON.parse(await readFile(join(panel, "🧪️tests/🔬️unit/image-original.json"), "utf8"));
const db = new Database(":memory:", { strict: true });
try {
  const oracle = db.query(`select coalesce($state = 'ready'
    and substr($hash, 1, 7) = 'blake3:'
    and length(substr($hash, 8)) = 64
    and substr($hash, 8) not glob '*[^0-9a-f]*'
    and coalesce(length($preview), 0) = 0, 0) as deferred`);
  const print = db.query("select $pixels * (1 - 2 * $cropEachSide) < 150 as low");
  for (const { name, state, hash, preview, deferred, pixels, cropEachSide = 0, lowResolution } of rows) {
    assert.equal(Boolean(oracle.get({ state, hash, preview }).deferred), deferred, name);
    if (pixels !== undefined) assert.equal(Boolean(print.get({ pixels, cropEachSide }).low), lowResolution, name);
    if (preview) {
      const image = await sharp(Buffer.from(preview.split(",")[1], "base64")).metadata();
      const expectedSide = state === "low_resolution" ? pixels : 20;
      assert.deepEqual([image.format, image.width, image.height], ["png", expectedSide, expectedSide], name);
    }
  }
  console.log(`SQLite agrees with all ${rows.length} Original-source decisions and the one-inch density cases`);
} finally { db.close(); }
const source = await readFile(join(panel, "🦀️.rs"), "utf8");
assert.ok(/fn original_without_preview\(/u.test(source), "Preflight must distinguish a recorded Original from a missing picture");
assert.equal(source.match(/original_without_preview\(/gu)?.length, 3, "The same classification applies to image frames and supported image cards");
assert.equal(source.match(/"image.original_unchecked"/gu)?.length, 1);
assert.ok(source.includes("picture.original_png_projection()") && source.includes("picture.print_issue()"),
  "Preflight must use the exact picture projection and shared PPI policy");
const proxyCheck = source.split("fn job_issues(")[1]?.split("fn card_finding(")[0] ?? "";
assert.ok(proxyCheck.includes("original_png_projection()") && proxyCheck.includes("print_issue()"),
  "The Original crop and fit must replace the proxy density finding");

if (flag === "--native-source") {
  const match = source.match(/^fn original_without_preview\([\s\S]*?^\}/mu);
  const optional = value => value === null ? "None" : "Some(" + JSON.stringify(value) + ")";
  const cases = rows.map(row => "(" + [JSON.stringify(row.name), optional(row.state), JSON.stringify(row.hash), optional(row.preview), row.deferred].join(",") + "),");
  assert.ok(match);
  await writeFile(new URL("./🗑️generated/image-original-preflight.rs", import.meta.url),
    match[0] + "\nfn main() { for (name, state, hash, preview, expected) in [" + cases.join("\n") +
    "] { assert_eq!(original_without_preview(state, hash, preview), expected, \"{name}\"); } println!(\"Rust matched every Original-source decision\"); }\n");
}
