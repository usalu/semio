/** 🧪️ Actor range input admission over the real Pack codec. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const {encodePackValue,decodePackValue,isPackInteger}=await import(resolve("🧰️framework/🔨️modules/🎁️packs/🟦️.ts"));
const source=readFileSync(resolve(".cache/drdispatch/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📥️range-input/🟦️.ts"),"utf8").replace(/^import .*;\n/gm,"").replace("export function admitRangePrepareV1","function admitRangePrepareV1");
const admit=new Function("isPackInteger",new Bun.Transpiler({loader:"ts"}).transformSync(source+"\nreturn admitRangePrepareV1;"))(isPackInteger);
const scope={activation:"7",bodyKey:"drawing.play.layers",treeKey:"drawing-play-layers",documentRevision:"a".repeat(64),expansionRevision:2,selectionRevision:3};
const args={authority:{appInstanceId:0,generation:"5",revision:"a".repeat(64),documentRevision:scope.documentRevision,topologyRevision:"a".repeat(64)},request:{version:1,requestId:11,scope,kind:"prepare",anchor:"drawing-play-layers␟a",focus:"drawing-play-layers␟z",expansion:{}}};
const decode=(x:any)=>decodePackValue(encodePackValue(x));
assert.deepEqual(admit(decode(args),"7"),{requestId:11,scope});assert.throws(()=>admit(decode(args),"8"));assert.throws(()=>admit(decode({...args,extra:1}),"7"));assert.throws(()=>admit(decode({...args,request:{...args.request,requestId:0}}),"7"));assert.throws(()=>admit(decode({...args,request:{...args.request,scope:{...scope,treeKey:"other"}}}),"7"));
console.log("PASS exact actor input scope using actual Pack codec");
