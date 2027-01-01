/** ⚡ Shares one bounded lexical witness across the IFC box and planar certificate families. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export const geometry=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry");
const app=resolve(geometry,"../../🧪️prototype/app.ts"),input="ifc-exact-solid-input.ts";
const hashes={
 "authored-closed-solid.ts":"6c9aee03c4da436cd77054c834b4bc30227ca85a4c2fceea59d598027a43df5e",
 "planar-convex-solid.ts":"aeede5b9c61673a67d1baec58ba908893bb1f492cf071552f7404efd11c13bf3",
 "closed-solid-preview.ts":"c973b998d9409a165f96d61bc85b92ba7cc0a20d479d5a0a603a29feacb707dd",
} as const;
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}
function remove(text:string,start:string,end:string){
 const first=text.indexOf(start),last=text.indexOf(end,first+start.length);
 assert.ok(first>=0&&last>first,start);
 return text.slice(0,first)+text.slice(last);
}

/** 🔏 Selects one immutable source parser for both certified shell paths. */
export async function exactSolidUpdates(){
 const updates=new Map<string,string>();
 for(const [name,expected] of Object.entries(hashes)){
  const path=resolve(geometry,name),source=await Bun.file(path).text();
  assert.equal(hash(source),expected,path);
  updates.set(path,source);
 }
 const path=resolve(geometry,input);
 assert.equal(await Bun.file(path).exists(),false,path);
 updates.set(path,await Bun.file(resolve(import.meta.dirname,input)).text());
 function patch(name:keyof typeof hashes,transform:(text:string)=>string){
  const path=resolve(geometry,name);
  updates.set(path,transform(updates.get(path)!));
 }
 function prepare(text:string,factory:string,coordinates:string,field:"real"|"numeric",rank:string){
  text=once(text,'import {IfcStepReader} from "../step-reader.ts";\nimport {prepareIfcStepSource} from "../step-source.ts";\n',
   'import {IfcExactSolidInput,IfcExactSolidInputError,ifcSolidInputControl} from "./ifc-exact-solid-input.ts";\n');
  text=text.replace(",parseIfc4x3Step,type IfcIoControl",",type IfcIoControl").replace(", parseIfc4x3Step, type IfcIoControl",", type IfcIoControl");
  text=once(text,`export async function ${factory}(source:string,request:IfcIoControl={}){`,
   `export async function ${factory}(source:string,request:IfcIoControl={},owner=new IfcExactSolidInput(source,request)){`);
  return once(text,
   ` const control={...request,maxEntities:Math.min(4096,request.maxEntities??4096),maxValues:Math.min(65536,request.maxValues??65536),batchSize:128};
 const snapshot=await parseIfc4x3Step(source,control),${coordinates}=await ${field==="real"?"exactVectors":"exactCoordinates"}(source,control);
 const entities=new Map(snapshot.entities.map(row=>[row.id,row]));`,
   ` const control=ifcSolidInputControl(request);
 const {entities,${field}:${coordinates}}=await IfcExactSolidInput.read(owner,source,request).catch(error=>{
  if(error instanceof IfcExactSolidInputError)return refuse(error.field==="rank"?"${rank}":"header");
  throw error;
 });`);
 }
 patch("authored-closed-solid.ts",text=>prepare(remove(text,"function decimal(token:string)","function reference("),
  "prepareIfcAuthoredClosedSolid","vectors","real","vector"));
 patch("planar-convex-solid.ts",text=>prepare(remove(text,"function exactDecimal(token:string)","function reference("),
  "prepareIfcPlanarConvexSolid","coordinates","numeric","coordinate-rank"));
 patch("closed-solid-preview.ts",text=>{
  text=once(text,'import type {IfcIoControl} from "../step.ts";',
   'import type {IfcIoControl} from "../step.ts";\nimport {IfcExactSolidInput} from "./ifc-exact-solid-input.ts";');
  text=once(text," let box:ReturnType<typeof prepareIfcAuthoredClosedSolid>|undefined;",
   " const input=new IfcExactSolidInput(source,control);\n let box:ReturnType<typeof prepareIfcAuthoredClosedSolid>|undefined;");
  return once(once(text,"prepareIfcAuthoredClosedSolid(source,control)","prepareIfcAuthoredClosedSolid(source,control,input)"),
   "prepareIfcPlanarConvexSolid(source,control)","prepareIfcPlanarConvexSolid(source,control,input)");
 });
 return updates;
}

if(import.meta.main){
 const updates=await exactSolidUpdates(),root=dirname(app);
 const plan=[...updates].map(([path,text])=>({file:relative(process.cwd(),path),before:hashes[path.slice(geometry.length+1) as keyof typeof hashes]??null,after:hash(text),bytes:Buffer.byteLength(text)}));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-exact-solid-input",updates,plan,planFile:"ifc-standalone-r390-plan.json"});
}
