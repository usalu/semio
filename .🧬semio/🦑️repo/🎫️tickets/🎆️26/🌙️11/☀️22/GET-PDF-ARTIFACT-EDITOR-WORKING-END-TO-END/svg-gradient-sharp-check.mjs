import sharp from "sharp";
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
const control = `<svg xmlns="http://www.w3.org/2000/svg" width="100" height="10"><defs><linearGradient id="control" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="100" y2="0"><stop offset="0" stop-color="#ff0000" stop-opacity="1"/><stop offset="1" stop-color="#0000ff" stop-opacity="1"/></linearGradient></defs><rect width="100" height="10" fill="url(#control)"/></svg>`;
async function render(bytes) { return sharp(bytes).removeAlpha().raw().toBuffer({resolveWithObject:true}); }
const reference=await render(Buffer.from(control)),actual=await render(await readFile(new URL("🗑️generated/svg-gradient-candidate.svg",import.meta.url)));
assert.equal(reference.info.width,100);assert.equal(reference.info.height,10);assert.equal(reference.info.channels,3);assert.deepEqual(actual.info,reference.info);
function rgb(out,x){const i=(5*out.info.width+x)*out.info.channels;return [...out.data.subarray(i,i+3)];}
const points=[5,25,50,75,95].map(x=>[x,rgb(reference,x),rgb(actual,x)]);
assert.ok(points[0][1][0]>points[0][1][2]);assert.ok(points[4][1][2]>points[4][1][0]);assert.ok(points.every(([,a,b])=>a.every((v,i)=>v===b[i])));console.log("Sharp/librsvg hand-authored control and candidate RGB",JSON.stringify(points));
