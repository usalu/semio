/** 🎨 Compares independently decoded pixels from exact Layout export downloads. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { fileSha256 } from "./layout-publication-proof.mjs";

const require = createRequire(import.meta.url);
const sharp = require("sharp");
const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const [baseline, candidate] = process.argv.slice(2);
assert.ok([baseline, candidate].every(name => typeof name === "string" && /^[a-z0-9-]{1,52}$/.test(name)));

async function raster(run, format) {
  const report = JSON.parse(readFileSync(join(generated, run, `${format}.json`), "utf8"));
  assert.equal(report.media.valid, true);
  const bytes = join(generated, run, `layout.${format}`);
  assert.equal(fileSha256(bytes), report.sha256, "download digest");
  const result = await sharp(bytes).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
  assert.equal(result.info.channels, 4);
  return result;
}

for (const format of ["svg", "png"]) {
  const [before, after] = await Promise.all([raster(baseline, format), raster(candidate, format)]);
  assert.equal(after.info.width, before.info.width, `${format} width`);
  assert.equal(after.info.height, before.info.height, `${format} height`);
  const pixels = before.info.width * before.info.height;
  assert.ok(after.data.equals(before.data), `${format} changed decoded pixels`);
  console.log(JSON.stringify({ format, pixels, exact: true }));
}
