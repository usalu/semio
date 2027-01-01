/** 📦 Extends exact solid admission to a larger STEP source with the same bounded shell verifier. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,onePassSolidUpdates} from "./ifc-r400-combined.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),io=dirname(geometry),app=resolve(geometry,"../../🧪️prototype/app.ts");
const input=resolve(geometry,"ifc-exact-solid-input.ts"),reader=resolve(io,"step-reader.ts");
const world=resolve(geometry,"authored-solid-world.ts"),type=resolve(geometry,"certified-type-solid.ts"),placed=resolve(geometry,"certified-placed-preview.ts");
const policy=resolve(io,"solid-source-limits.ts");
const prior=new Map([
 [input,"94ec81339ed8ec41115520e508fced90a06f1465d069776cbb0b8c45cb8b29ec"],
 [reader,"807941e2812e90dfd546666d319ed961d3321891d52148647e24bf7fb0c48e67"],
 [world,"fd0e0886b0f7cc7742cb98f32c6466dd0c396a3b53b1ce35480b7de97c20e78a"],
 [type,"fd721372cc282493ab9bd6fece7ac60576c4fa753c509b3ef0a443ba3c3aa38c"],
 [placed,"187c18aaa64b2b78fa459e67f0f5570829ef5905aea6250dddbb15095eda2f53"],
 [planar,"5e66ec20b093bbb6bfa81d11dfbd5846040af51b6f2618ad54c7edad83d99b9a"],
 [app,"0e269566ca501a9a383aebc52d894ba636fe2d153fba7550676f15fd634bf3d9"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🧭 Sets one scoped admission budget for exact Model and Type evaluation. */
export async function largerSolidUpdates(){
 const current=await Bun.file(input).text();
 const updates=hash(current)===prior.get(input)?new Map<string,string>():await onePassSolidUpdates();
 for(const [path,pin] of prior){
  const source=updates.get(path)??await Bun.file(path).text();
  assert.equal(hash(source),pin,path);
  updates.set(path,source);
 }
 const replace=(path:string,before:string,after:string)=>updates.set(path,once(updates.get(path)!,before,after));
 const addImport=(path:string,names:string,via:string="../solid-source-limits.ts")=>{
  const source=updates.get(path)!;
  const line=source.indexOf("\n");
  updates.set(path,source.slice(0,line+1)+"import {"+names+"} from "+JSON.stringify(via)+";\n"+source.slice(line+1));
 };
 assert.equal(await Bun.file(policy).exists(),false);
 updates.set(policy,`/** 🔢 Bounds the source and ownership work for certified IFC solid previews. */
export const IFC_SOLID_SOURCE_MAX_BYTES=1_048_576;
export const IFC_SOLID_SOURCE_MAX_ENTITIES=16_384;
export const IFC_SOLID_SOURCE_MAX_VALUES=262_144;

/** 📏 Measures the original IFC source in bytes before admitting its exact topology. */
export function hasIfcSolidSourceSize(source:string):boolean{
 return source.length<=IFC_SOLID_SOURCE_MAX_BYTES&&
  (source.length*3<=IFC_SOLID_SOURCE_MAX_BYTES||new TextEncoder().encode(source).length<=IFC_SOLID_SOURCE_MAX_BYTES);
}
`);
 addImport(input,"IFC_SOLID_SOURCE_MAX_ENTITIES,IFC_SOLID_SOURCE_MAX_VALUES");
 replace(input,"maxEntities:Math.min(4096,request.maxEntities??4096),maxValues:Math.min(65536,request.maxValues??65536)",
  "maxEntities:Math.min(IFC_SOLID_SOURCE_MAX_ENTITIES,request.maxEntities??IFC_SOLID_SOURCE_MAX_ENTITIES),maxValues:Math.min(IFC_SOLID_SOURCE_MAX_VALUES,request.maxValues??IFC_SOLID_SOURCE_MAX_VALUES)");
 addImport(reader,"IFC_SOLID_SOURCE_MAX_ENTITIES","./solid-source-limits.ts");
 replace(reader,"this.#coordinateTotal+pending.tokens.length>=20000",
  'this.#coordinateTotal+pending.tokens.length>=(this.#coordinateMode==="solid"?IFC_SOLID_SOURCE_MAX_ENTITIES*3:20000)');
 replace(reader,"value.value.length<=3&&this.#coordinateValues.size<4096",
  "value.value.length<=3&&this.#coordinateValues.size<IFC_SOLID_SOURCE_MAX_ENTITIES");
 addImport(world,"hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES");
 replace(world,'source.length > 250000 || new TextEncoder().encode(source).length > 250000','!hasIfcSolidSourceSize(source)');
 const worldText=updates.get(world)!;
 assert.equal(worldText.split("graph.snapshot.entities.length>4096").length,3);
 updates.set(world,worldText.replaceAll("graph.snapshot.entities.length>4096","graph.snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES"));
 addImport(type,"hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES");
 replace(type,'!source||source.length>250000||new TextEncoder().encode(source).length>250000','!source||!hasIfcSolidSourceSize(source)');
 replace(type,"snapshot.entities.length>4096","snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES");
 addImport(placed,"hasIfcSolidSourceSize,IFC_SOLID_SOURCE_MAX_ENTITIES");
 replace(placed," if(!source)return geometry;"," if(!source||snapshot.entities.length>IFC_SOLID_SOURCE_MAX_ENTITIES)return geometry;");
 replace(placed,"!text||text.length>250000||new TextEncoder().encode(text).length>250000","!text||!hasIfcSolidSourceSize(text)");
 addImport(planar,"hasIfcSolidSourceSize");
 replace(planar,"source.length>250000||new TextEncoder().encode(source).length>250000","!hasIfcSolidSourceSize(source)");
 addImport(app,"IFC_SOLID_SOURCE_MAX_ENTITIES","../🚪️io/solid-source-limits.ts");
 replace(app,"snapshot.entities.length<=4096&&geometry.diagnostics.some","snapshot.entities.length<=IFC_SOLID_SOURCE_MAX_ENTITIES&&geometry.diagnostics.some");
 return updates;
}

/** 🧾 Selects only the source delta over the preceding single-pass release. */
export async function largerSolidReleaseUpdates(){
 const updates=await largerSolidUpdates();
 return new Map([...prior.keys(),policy].map(path=>[path,updates.get(path)!]));
}

if(import.meta.main){
 const updates=await largerSolidUpdates(),root=dirname(app);
 const plan=[...prior.keys(),policy].map(file=>{
  const source=updates.get(file)!;
  return {file:relative(process.cwd(),file),before:prior.get(file)??null,
   after:hash(source),bytes:Buffer.byteLength(source)};
 });
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-larger-solid-source",updates,plan,planFile:"ifc-standalone-r401-plan.json"});
}
