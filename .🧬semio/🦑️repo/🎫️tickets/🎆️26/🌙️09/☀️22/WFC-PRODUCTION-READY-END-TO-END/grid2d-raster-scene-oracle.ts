/** 🧪️ Independently checks a produced Grid2D raster-source lane with Sharp. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";
const input = process.argv[2];
assert.ok(input, "expected a produced raster-source JSON lane");
const fixture = JSON.parse(await readFile("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster.json", "utf8"));
const expected = Buffer.from(fixture.rows.flatMap((row: string) => [...row].flatMap(index => fixture.palette[Number(index)])));
const entries = JSON.parse(await readFile(input, "utf8"));
assert.ok(Array.isArray(entries));
assert.equal(entries.length, 1);
assert.ok(Array.isArray(entries[0]) && entries[0].length === 2);
assert.match(entries[0][0], /^wfc-grid2d-[0-9]+-[a-f0-9]{64}$/);
assert.match(entries[0][1], /^data:image\/png;base64,/);
const decoded = await sharp(Buffer.from(entries[0][1].slice(22), "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
assert.equal(decoded.info.width, fixture.width);
assert.equal(decoded.info.height, fixture.height);
assert.deepEqual(decoded.data, expected);
console.log("Produced one-asset raster lane matches the neutral tile via Sharp.");
