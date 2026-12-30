import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./engine-demo.json" with { type: "json" };
const codecPath=resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts");
const binaryPath=resolve("🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🟦️.ts");
const codec=await Bun.file(codecPath).text(), binary=await Bun.file(binaryPath).text();
const start=codec.indexOf("//#region 🔖️PackValueCodec"), encode=codec.indexOf("export function encodePackValue(",start), end=codec.indexOf("\n}\n",encode)+3;
assert.ok(start>=0&&encode>=0&&end>=3);
const current=`export function writeF64(out: number[], value: number, scratch = new DataView(new ArrayBuffer(8))): void {\n  scratch.setFloat64(0, value, true);\n  for (let index = 0; index < 8; index++) out.push(scratch.getUint8(index));\n}`;
const previous=`export function writeF64(out: number[], value: number): void {\n  const buffer = new ArrayBuffer(8);\n  new DataView(buffer).setFloat64(0, value, true);\n  for (const byte of new Uint8Array(buffer)) out.push(byte);\n}`;
assert.equal(binary.split(current).length,2);
const prefix='import { readF64, readVarintU64, writeF64, writeVarintU64 } from "../📡️replication/🚪️io/💾️binary/🟦️.ts";\n';
async function load(before: boolean) {
 const built=await Bun.build({entrypoints:[codecPath],target:"browser",format:"esm",plugins:[{name:"profile-wire-writer",setup(build){
  build.onLoad({filter:/🎁️packs\/🟦️\.ts$/u},()=>({contents:prefix+codec.slice(start,end),loader:"ts"}));
  build.onLoad({filter:/💾️binary\/🟦️\.ts$/u},()=>({contents:before?binary.replace(current,previous):binary,loader:"ts"}));
 }}]});
 if(!built.success)throw new AggregateError(built.logs);
 return import(`data:text/javascript;base64,${Buffer.from(await built.outputs[0]!.text()).toString("base64")}`);
}
const old=await load(true),now=await load(false),db=new Database(":memory:");
try {
 const check=(a:Uint8Array,b:Uint8Array)=>{assert.deepEqual(a,b);assert.equal(db.query("SELECT hex(?1)=hex(?2) AS same").get(a,b).same,1)};
 const edge={nodes:[{id:"雪𝄞",values:[0,-0,NaN,Infinity,-Infinity,Number.MIN_VALUE,-Number.MIN_VALUE,Number.MAX_VALUE,-Number.MAX_VALUE,1/3],nested:{bytes:new Uint8Array([0,1,128,255])}}],edges:[],viewport:fixture.scene.viewport};check(old.encodePackValue(edge),now.encodePackValue(edge));
 const samples=[];
 for(const size of [2000,10000]){
  const node=fixture.scene.nodes[1],scene={nodes:Array.from({length:size},(_,i)=>({...node,id:`node-${i}`,x:(i%50)*150,y:Math.floor(i/50)*150})),edges:[],viewport:fixture.scene.viewport};
  for(let trial=0;trial<4;trial++){
   let a:Uint8Array,b:Uint8Array,beforeMs:number,afterMs:number,mark:number;
   if(trial%2===0){mark=performance.now();a=old.encodePackValue(scene);beforeMs=performance.now()-mark;mark=performance.now();b=now.encodePackValue(scene);afterMs=performance.now()-mark;}
   else{mark=performance.now();b=now.encodePackValue(scene);afterMs=performance.now()-mark;mark=performance.now();a=old.encodePackValue(scene);beforeMs=performance.now()-mark;}
   check(a,b);samples.push({size,trial,bytes:a.byteLength,beforeMs,afterMs});
  }
 }
 console.log(JSON.stringify({runtime:`Bun ${Bun.version} (JavaScriptCore)`,codecSha256:createHash("sha256").update(codec).digest("hex"),writerSha256:createHash("sha256").update(binary).digest("hex"),oracle:"SQLite exact blob equality",edgeCases:"passed",samples}));
} finally {db.close()}
