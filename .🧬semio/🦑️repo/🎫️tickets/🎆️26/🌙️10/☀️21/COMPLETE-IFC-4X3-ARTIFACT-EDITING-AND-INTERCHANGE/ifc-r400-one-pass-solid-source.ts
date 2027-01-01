/** 🧰 Captures exact solid coordinates while decoding IFC STEP topology. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,ownedTopologyUpdates} from "./ifc-r399-owned-topology.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const geometry=dirname(planar),app=resolve(geometry,"../../🧪️prototype/app.ts");
const input=resolve(geometry,"ifc-exact-solid-input.ts"),step=resolve(geometry,"../step.ts"),reader=resolve(geometry,"../step-reader.ts");
const prior=new Map([
 [input,"4e202167efea29841fbf73321d816f3d26de68e6bfda4568496bc30f02e29fe7"],
 [step,"5bbdbec4927093cdf8374db74833174b72d6c65e1c45b1ae711ec631af60dbd5"],
 [reader,"d3920e268470901fe20215fb0daaaccf49d522c484c2d68b8ac0c0e1d3d3d3bc"],
]);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🔬 Preserves the original decimal tokens without a second STEP traversal. */
export async function onePassSolidUpdates(){
 const current=await Bun.file(input).text();
 const updates=hash(current)===prior.get(input)?new Map<string,string>():await ownedTopologyUpdates();
 for(const [path,pin] of prior){
  const source=updates.get(path)??await Bun.file(path).text();
  assert.equal(hash(source),pin,path);
  updates.set(path,source);
 }
 const replace=(path:string,before:string,after:string)=>updates.set(path,once(updates.get(path)!,before,after));
 replace(reader," #coordinateEnabled=false;"," #coordinateMode:\"point-list\"|\"solid\"|undefined;");
 replace(reader," enableOwnedCoordinateCapture():void{this.#coordinateEnabled=true;}"," enableOwnedCoordinateCapture(mode:\"point-list\"|\"solid\"):void{this.#coordinateMode=mode;}");
 replace(reader,"{this.#coordinateEnabled=false;const result=this.#coordinateValues","{this.#coordinateMode=undefined;const result=this.#coordinateValues");
 replace(reader,"if(token.length>64||","if(token.length>(this.#coordinateMode===\"solid\"?104:64)||");
 replace(reader,"pending.invalid||depth!==2",'pending.invalid||depth!==(this.#coordinateMode==="solid"?1:2)');
 replace(reader,`const value=args[0];if(value?.kind!=="aggregate"||value.value.length===0||value.value.length>2048`,
 `const value=args[0];if(this.#coordinateMode==="solid"){
   if(args.length===1&&value?.kind==="aggregate"&&value.value.length===pending.tokens.length&&
      value.value.length<=3&&this.#coordinateValues.size<4096){
    this.#coordinateTotal+=pending.tokens.length;
    this.#coordinateValues.set(id,[pending.tokens]);
   }
   return;
  }
  if(value?.kind!=="aggregate"||value.value.length===0||value.value.length>2048`);
 replace(reader,'if(real){this.#coordinateToken(token,depth);return ifcReal(Number(token));}if(token.replace',
  'if(real||this.#coordinateMode==="solid")this.#coordinateToken(token,depth);if(real)return ifcReal(Number(token));if(token.replace');
 replace(reader,'if(this.#coordinateEnabled&&name==="IFCCARTESIANPOINTLIST3D")',
  'if(this.#coordinateMode==="point-list"&&name==="IFCCARTESIANPOINTLIST3D"||this.#coordinateMode==="solid"&&(name==="IFCCARTESIANPOINT"||name==="IFCDIRECTION"))');
 replace(step,"capture=false):Promise<{snapshot:IfcSnapshot;coordinates:Map<bigint,string[][]>}>", 'capture:false|"point-list"|"solid"=false):Promise<{snapshot:IfcSnapshot;coordinates:Map<bigint,string[][]>}>');
 replace(step,"if(capture)reader.enableOwnedCoordinateCapture();","if(capture)reader.enableOwnedCoordinateCapture(capture);");
 replace(step," const {snapshot,coordinates}=await parseIfcCoordinatesInternal(source,control,true);",
  ' const {snapshot,coordinates}=await parseIfcCoordinatesInternal(source,control,"point-list");');
 replace(step,"/** 📐 Evaluates a bounded Boolean on one privately parsed source; this witness is not transferable authority. */",
  `/** 📍 Captures authored numeric tokens while admitting one exact solid source graph. */
export function parseIfcSolidCoordinates(source:string,control:IfcIoControl){
 return parseIfcCoordinatesInternal(source,control,"solid");
}

/** 📐 Evaluates a bounded Boolean on one privately parsed source; this witness is not transferable authority. */`);
 replace(input,`import {IfcStepReader} from "../step-reader.ts";
import {prepareIfcStepSource} from "../step-source.ts";
import {parseIfc4x3Step,type IfcIoControl} from "../step.ts";
import type {IfcEntity,IfcSnapshot}`,
 `import {ifcCheckpoint,parseIfcSolidCoordinates,type IfcIoControl} from "../step.ts";
import type {IfcEntity}`);
 replace(input," #topology:Promise<IfcSnapshot>|undefined;"," #topology:ReturnType<typeof parseIfcSolidCoordinates>|undefined;");
 replace(input,` static topology(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#topology??=parseIfc4x3Step(source,ifcSolidInputControl(request));
 }
 static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  const topology=IfcExactSolidInput.topology(owner,source,request);
  return owner.#pending??=readInput(source,request,topology);
 }`,
 ` static async topology(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  return (await this.#capture(owner,source,request)).snapshot;
 }
 static read(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  const topology=this.#capture(owner,source,request);
  return owner.#pending??=readInput(request,topology);
 }
 static #capture(owner:IfcExactSolidInput,source:string,request:IfcIoControl){
  request.signal?.throwIfAborted();
  if(owner.#source!==source||owner.#request!==request)throw Error("ifc.brep.exact-input.owner");
  return owner.#topology??=parseIfcSolidCoordinates(source,ifcSolidInputControl(request));
 }`);
 const body=updates.get(input)!,at=body.indexOf("async function readInput(");
 assert.ok(at>0);
 updates.set(input,body.slice(0,at)+`async function readInput(request:IfcIoControl,topology:ReturnType<typeof parseIfcSolidCoordinates>):Promise<Input>{
 const {snapshot,coordinates}=await topology;
 const control=ifcSolidInputControl(request);
 const real=new Map<bigint,Point>(),numeric=new Map<bigint,Point>(),entities=new Map<bigint,IfcEntity>();
 for(const [index,entity] of snapshot.entities.entries()){
  if(index%128===0)await ifcCheckpoint(control,"solid-coordinates",index,snapshot.entities.length);
  const {id,name,args}=entity;
  entities.set(id,entity);
  if(entity.complex?.length||name!=="IFCCARTESIANPOINT"&&name!=="IFCDIRECTION")continue;
  const values=args[0];
  if(values?.kind!=="aggregate"||args.length!==1)throw new IfcExactSolidInputError("rank");
  if(values.value.length>3)throw new IfcExactSolidInputError("rank");
  const tokens=coordinates.get(id)?.[0];
  if(tokens?.length!==3)continue;
  const [a,b,c]=tokens.map(decimal);
  if(!a||!b||!c)continue;
  const point:Point=[a.value,b.value,c.value];
  numeric.set(id,point);
  if(a.hasPoint&&b.hasPoint&&c.hasPoint)real.set(id,point);
 }
 await ifcCheckpoint(control,"solid-coordinates",snapshot.entities.length,snapshot.entities.length);
 return {entities,real,numeric};
}
`);
 return updates;
}

if(import.meta.main){
 const updates=await onePassSolidUpdates(),root=dirname(app);
 const plan=[...prior].map(([file,before])=>{
  const source=updates.get(file)!;
  return {file:relative(process.cwd(),file),before,after:hash(source),bytes:Buffer.byteLength(source)};
 });
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-one-pass-solid-source",updates,plan,planFile:"ifc-standalone-r400-plan.json"});
}
