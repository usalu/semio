/** 🖼️ Replays the inherited textured editing journey under the supported sidedness contract. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {plugin} from "bun";

const source=resolve(import.meta.dirname,"ifc-texture-owned-preview-browser.test.ts");
const stale='  expect(await page.locator("#status").textContent()).toContain("Texture transform unsupported");';
const proof='  expect(await page.locator("#status").textContent()).toContain("Pixel texture");\n  expect(await download()).toEqual(await readFile(vector.fixture));';
const text=await Bun.file(source).text();
assert.equal(text.split(stale).length,2);
plugin({name:"r379-owned-texture-proof",setup(builder){
 builder.onLoad({filter:/ifc-texture-owned-preview-browser[.]test[.]ts$/u},({path})=>
  path===source?{contents:text.replace(stale,()=>proof),loader:"ts",resolveDir:import.meta.dirname}:undefined);
}});
