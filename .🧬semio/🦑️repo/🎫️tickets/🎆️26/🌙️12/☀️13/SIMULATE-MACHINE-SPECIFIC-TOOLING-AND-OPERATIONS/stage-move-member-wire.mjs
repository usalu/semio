import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
import { parse as parseGraphQL } from "graphql";
import { applyEdits, modify } from "jsonc-parser";
import protobuf from "protobufjs";
import { binary64 } from "@semio-tech/framework/value/ieee754";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const measure={measure:"moveMember",offset:[0.02,-0.01,0]}, edits=[];
const replace=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,b)};
for(const [file,at] of [
 ["🔣️.json",["$defs","Process3dMeasure","oneOf"]],
 ["🧬️mutations/🌱create-step/🧬️schema/🔣️.json",["properties","step","properties","measure","oneOf"]],
 ["🧬️mutations/📐replace-step-measure/🧬️schema/🔣️.json",["properties","newMeasure","oneOf"]],
]){
 const path=root+file,before=await readFile(path,"utf8");
 const list=json=>at.reduce((v,k)=>v[k],json);
 assert(!list(JSON.parse(before)).some(v=>v.properties.measure.const==="moveMember"));
 const variant={type:"object",properties:{measure:{const:"moveMember"},offset:{type:"array",items:{type:"number"},minItems:3,maxItems:3,not:{items:{const:0}}}},required:["measure","offset"],additionalProperties:false};
 const after=applyEdits(before,modify(before,[...at,-1],variant,{isArrayInsertion:true,formattingOptions:{insertSpaces:true,tabSize:2}}));
 const decoded=JSON.parse(after);
 const accepts=new Ajv({strict:false,strictNumbers:true}).compile({oneOf:list(decoded),$defs:decoded.$defs});
 assert(accepts(measure),JSON.stringify(accepts.errors));
 for(const bad of [{...measure,offset:[0,-0,0]},{...measure,offset:[1,2]},{...measure,offset:[1,2,3,4]},{...measure,offset:[Infinity,1,0]},{...measure,pose:{}},{measure:"moveMember"}]) assert(!accepts(bad),JSON.stringify(bad));
 edits.push([path,before,after]);
}
for(const parent of ["","📸️snapshot/"]){
 const gp=root+parent+"🔗️.graphql",pp=root+parent+"🛰️.proto",graph=await readFile(gp,"utf8"),proto=await readFile(pp,"utf8");
 const line=graph.split("\n").find(l=>l.startsWith("union Process3dMeasure = "));
 const ga=replace(graph,line,line+" | Process3dMeasureMoveMember")+"\ntype Process3dMeasureMoveMember { measure: String! offset: [Binary64Word!]! }\n";
 assert(parseGraphQL(ga).definitions.some(d=>d.name?.value==="Process3dMeasureMoveMember"));
 const anchor=proto.split("\n").find(l=>l.includes("Process3dMeasureTwistDrill twist_drill = 18;"));
 const pa=replace(proto,anchor,anchor+"\n    Process3dMeasureMoveMember move_member = 19;")+"\nmessage Process3dMeasureMoveMember { repeated double offset = 1; }\n";
 const parsed=protobuf.parse(pa),type=parsed.root.lookupType(parsed.package+".Process3dMeasure");
 assert.equal(type.fields.moveMember.id,19);
 const payload={moveMember:{offset:measure.offset}};
 assert.deepEqual(type.toObject(type.decode(type.encode(type.fromObject(payload)).finish()),{defaults:true}),payload);
 edits.push([gp,graph,ga],[pp,proto,pa]);
}
const tp=root+"📸️snapshot/🟦️.ts",ts=await readFile(tp,"utf8");
const line=ts.split("\n").find(l=>l.startsWith("export type Process3dMeasure="));
let ta=replace(ts,line,line.slice(0,-1)+'|{measure:"moveMember";offset:[Binary64,Binary64,Binary64]};');
const anchor='export function parseProcess3dMeasure(v:unknown):Process3dMeasure{const r=processRecord(v),pose=parseProcess3dPose(r.pose);';
ta=replace(ta,anchor,'export function parseProcess3dMeasure(v:unknown):Process3dMeasure{const r=processRecord(v);if(r.measure==="moveMember"){const offset=triple(r.offset),values=offset.map(binary64Value);if(Object.hasOwn(r,"pose")||!values.every(Number.isFinite)||!values.some(v=>v!==0))throw Error("Invalid member offset");return{measure:"moveMember",offset};}const pose=parseProcess3dPose(r.pose);');
edits.push([tp,ts,ta]);
const scalar=import.meta.resolve("@semio-tech/framework/value/ieee754");
const source=new Bun.Transpiler({loader:"ts"}).transformSync(ta.replaceAll("@semio-tech/framework/value/ieee754",scalar));
const projected=await import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"));
const native={measure:"moveMember",offset:measure.offset.map(binary64)};
assert.deepEqual(projected.parseProcess3dMeasure(native),native);
for(const offset of [[0,0,0],[1,2],[Infinity,0,0],[NaN,0,1]]) assert.throws(()=>projected.parseProcess3dMeasure({measure:"moveMember",offset:offset.map(binary64)}));
if(Bun.argv.includes("--apply")) { const {writeFile} = await import("node:fs/promises"); for(const [path,before] of edits) assert.equal(await readFile(path,"utf8"),before,path); for(const [path,before,after] of edits){assert.equal(await readFile(path,"utf8"),before,path);await writeFile(path,after);} }
console.log((Bun.argv.includes("--apply") ? "Published" : "Verified prospective") + " MoveMember wire format in " + edits.length + " projections");
