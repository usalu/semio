import { readFile } from "node:fs/promises";
import { stripTypeScriptTypes } from "node:module";
import { runInNewContext } from "node:vm";
import assert from "node:assert/strict";
import test from "node:test";
const source = await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🟦️.ts', import.meta.url), "utf8");
const fixture = JSON.parse(await readFile(new URL('../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️cache-limit.json', import.meta.url), "utf8"));
const keep = source.match(/function keep\(key:Uint8Array,longestSide:number\|undefined,image:PixelImage\):void\{[\s\S]*?\n\}/)?.[0];
const cached = source.match(/export function cachedPicture\(key:Uint8Array,longestSide\?:number\):PixelImage\|undefined\{[\s\S]*?\n\}/)?.[0];
const result = source.match(/ result\(\):PixelImage\|undefined\{[^\n]*\}/)?.[0];
const pixel = source.match(/ private pixel\(\):void\{[\s\S]*?\n \}/)?.[0];
const cancel = source.match(/ cancel\(\):void\{[^\n]*\}/)?.[0];
assert.ok(keep && cached && result && pixel && cancel, "production methods present");
function make(limit = fixture.limit) {
 const cache = new Map(), entryKey = (key, side) => `${key}:${side ?? ""}`;
 const code = stripTypeScriptTypes(`${cached.replace("export ", "")}\n${keep}\n${result.replace(" result(", "function result(")}\n${pixel.replace(" private pixel(", "function pixel(")}\n${cancel.replace(" cancel(", "function cancel(")}\n({cachedPicture,keep,result,pixel,cancel})`, { mode: "strip" });
 return { cache, ...runInNewContext(code, { cache, entryKey, CACHE_BYTES: limit, orientedSize: (w,h) => [w,h], orientedSource: (_w,_h,_orientation,x,y) => [x,y] }) };
}
test("production cache observes the neutral admission and eviction fixture", () => {
 const { cache, keep, cachedPicture } = make();
 for (const [index, step] of fixture.steps.entries()) {
  if (step.put) { const row = step.put; keep(row.key, row.side ?? undefined, { key: row.key, side: row.side, kind: row.kind, pixels: { length: row.bytes } }); }
  else cachedPicture(step.touch.key, step.touch.side ?? undefined);
  assert.deepEqual([...cache.values()].map(item => [item.key, item.side, item.kind, item.pixels.length]), step.expected, `step ${index + 1}`);
 }
});
test("completed job returns its own result after cache absence", () => {
 const { result } = make(), image = { pixels: { length: 20 } };
 assert.equal(result.call({ phase: 4, resultImage: image, key: 42, longestSide: undefined }), image);
});

test("last decoded pixel remains available when oversized and cancel releases job reference", () => {
 const { cache, pixel, result, cancel } = make(1);
 const image = { width: 1, height: 1, pixels: new Uint8Array([9, 8, 7, 255]) };
 const job = { key: 42, longestSide: undefined, image, output: { width: 1, height: 1, pixels: new Uint8Array(4) }, orientation: 0, at: 0, phase: 3 };
 pixel.call(job);
 assert.equal(cache.size, 0);
 assert.deepEqual([...result.call(job).pixels], [9, 8, 7, 255]);
 cancel.call(job);
 assert.equal(result.call(job), undefined);
});
