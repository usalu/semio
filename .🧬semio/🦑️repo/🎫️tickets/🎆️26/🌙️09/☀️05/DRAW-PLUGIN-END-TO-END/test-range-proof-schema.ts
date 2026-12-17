/** 🧪️ Cross-check the staged ready proof parser against its independent JSON schema. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const root=".cache/drdispatch/tree/🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/";
const source=readFileSync(resolve(root+"🟦️.ts"),"utf8");
const a=source.indexOf("function object("),b=source.indexOf("/** 🧺️",a),c=source.indexOf("function text("),d=source.indexOf("function appChannelVersion(",c),e=source.indexOf("export type BrowserActorRangeReadyProofV1"),f=source.indexOf("export function parseBrowserActorActionResultV1",e);
assert(a>=0&&b>a&&c>=0&&d>c&&e>=0&&f>e);
const script=source.slice(a,b)+source.slice(c,d).replace("export function requireTypedOperationAckSettlementV1","function requireTypedOperationAckSettlementV1")+source.slice(e,f).replace("export type BrowserActorRangeReadyProofV1","type BrowserActorRangeReadyProofV1")+"\nreturn rangeReadyProof;";
const parse=new Function(new Bun.Transpiler({loader:"ts"}).transformSync(script))();
const ack=(sequence:number)=>({kind:"typed-operation-ack-settled-v1",receiver:0,operation:"7",generation:"2",sequence,attempt:1,accepted:true});
const scope={activation:"7",bodyKey:"drawing.play.layers",treeKey:"drawing-play-layers",documentRevision:"a".repeat(64),expansionRevision:2,selectionRevision:3};
const proof={kind:"tree-range-ready-settled-v1",actionSequence:4,receiver:0,operation:"7",generation:"2",reservation:{actionSequence:4,operation:"7",generation:"2"},ready:{lane:16,sequence:3,attempt:1,settlement:ack(3)},terminal:{lane:10,sequence:4,attempt:1,settlement:ack(4),marker:"typed-operation-complete"},value:{kind:"ready",version:1,requestId:11,scope,candidate:"candidate",targetCount:2}};
assert.deepEqual(parse(proof,4,"7"),proof);
for(const value of [{...proof,receiver:1},{...proof,reservation:{...proof.reservation,operation:"8"}},{...proof,ready:{...proof.ready,settlement:{...proof.ready.settlement,accepted:false}}},{...proof,terminal:{...proof.terminal,sequence:3}},{...proof,value:{...proof.value,scope:{...scope,activation:"8"}}},{...proof,extra:true}])assert.throws(()=>parse(value,4,"7"));
const require=createRequire(resolve("🧰️framework/🟦️.ts"));const Ajv=require("ajv");const schema=JSON.parse(readFileSync(resolve(".cache/drdispatch/tree/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧬️schema/🔣️.json"),"utf8"));const validate=new Ajv({strict:false}).compile({$ref:"#/definitions/treeRangeReadyProofV1",definitions:schema.definitions});
assert.equal(validate(proof),true);assert.equal(validate({...proof,extra:true}),false);assert.equal(validate({...proof,ready:{...proof.ready,settlement:{...proof.ready.settlement,accepted:false}}}),false);
console.log("PASS strict typed range proof and independent schema");
