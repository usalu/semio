import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./engine-demo.json" with { type: "json" };

const sourcePath = resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts");
const original = await Bun.file(sourcePath).text();
const start = original.indexOf("//#region 🔖️PackValueCodec"), encode = original.indexOf("export function encodePackValue(", start);
const end = original.indexOf("\n}\n", encode) + 3;
assert.ok(start >= 0 && encode >= 0 && end >= 3);
const core = original.slice(start, end);
const replaceOnce = (text: string, a: string, b: string): string => { assert.equal(text.split(a).length, 2, a); return text.replace(a, b); };
let candidate = core;
candidate = replaceOnce(candidate, "blobs: PackBlob[] = []): void {", "blobs: PackBlob[], scratch: DataView, octets: Uint8Array): void {");
candidate = replaceOnce(candidate, "writeF64(out, value);", "scratch.setFloat64(0, value, true); for (const byte of octets) out.push(byte);");
candidate = replaceOnce(candidate, "packEncodeValue(item, symbolIndex, out, blobs);", "packEncodeValue(item, symbolIndex, out, blobs, scratch, octets);");
candidate = replaceOnce(candidate, "packEncodeValue(entryValue, symbolIndex, out, blobs);", "packEncodeValue(entryValue, symbolIndex, out, blobs, scratch, octets);");
candidate = replaceOnce(candidate, "packEncodeValue(value, symbolIndex, out, blobs);", "const buffer = new ArrayBuffer(8); const scratch = new DataView(buffer); const octets = new Uint8Array(buffer); packEncodeValue(value, symbolIndex, out, blobs, scratch, octets);");
const prefix = 'import { readF64, readVarintU64, writeF64, writeVarintU64 } from "../📡️replication/🚪️io/💾️binary/🟦️.ts";\n';
async function load(contents: string) {
  const built = await Bun.build({ entrypoints: [sourcePath], target: "browser", format: "esm", plugins: [{ name: "isolate-codec", setup(build) {
    build.onLoad({ filter: /🎁️packs\/🟦️\.ts$/u }, () => ({ contents: prefix + contents, loader: "ts" }));
  } }] });
  if (!built.success) throw new AggregateError(built.logs);
  return import(`data:text/javascript;base64,${Buffer.from(await built.outputs[0]!.text()).toString("base64")}`);
}
const base = await load(core), experiment = await load(candidate), db = new Database(":memory:");
try {
 const edges = { nodes: [{ id: "雪𝄞", values: [0, -0, NaN, Infinity, -Infinity, Number.MIN_VALUE, -Number.MIN_VALUE, Number.MAX_VALUE, -Number.MAX_VALUE, 1 / 3], nested: { bytes: new Uint8Array([0, 1, 128, 255]) } }], edges: [], viewport: fixture.scene.viewport };
 const check = (a: Uint8Array, b: Uint8Array) => { assert.deepEqual(a, b); assert.equal(db.query("SELECT hex(?1)=hex(?2) AS same").get(a,b).same,1); };
 check(base.encodePackValue(edges),experiment.encodePackValue(edges));
 const samples = [];
 for (const size of [2000,10000]) {
  const node=fixture.scene.nodes[1];const scene={nodes:Array.from({length:size},(_,i)=>({...node,id:`node-${i}`,x:(i%50)*150,y:Math.floor(i/50)*150})),edges:[],viewport:fixture.scene.viewport};
  for(let trial=0;trial<4;trial++){
   let a:Uint8Array,b:Uint8Array,originalMs:number,candidateMs:number,mark:number;
   if(trial%2===0){mark=performance.now();a=base.encodePackValue(scene);originalMs=performance.now()-mark;mark=performance.now();b=experiment.encodePackValue(scene);candidateMs=performance.now()-mark;}
   else{mark=performance.now();b=experiment.encodePackValue(scene);candidateMs=performance.now()-mark;mark=performance.now();a=base.encodePackValue(scene);originalMs=performance.now()-mark;}
   check(a,b);samples.push({size,trial,bytes:a.byteLength,originalMs,candidateMs});
  }
 }
 console.log(JSON.stringify({runtime:`Bun ${Bun.version} (JavaScriptCore)`,sourceSha256:createHash("sha256").update(original).digest("hex"),edgeCases:"passed",oracle:"SQLite exact blob equality",samples}));
} finally { db.close(); }
