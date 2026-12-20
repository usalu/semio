import {createHash} from "node:crypto";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {comparePhysicalSourceExtentV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {compareUtf8PathsV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📦️row-table/🟦️.ts";
import extentSchema from "../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/extent.json" with {type:"json"};
import type {CargoCompilationGraphV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🕸️units/🟦️.ts";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🔣️.json" with {type:"json"};

type Extents=Parameters<typeof comparePhysicalSourceExtentV1>[2];
type ReadSet=Readonly<{version:1;graph:string;recipe:string;metadataManifests:readonly string[];extents:Extents;units:readonly Readonly<{id:string;inputs:readonly string[];generated:string}>[]}>;
type DeclaredFile=Readonly<{path:string;digest:string}>;
type Recipe=Readonly<{digest:string;manifest:DeclaredFile;lock:DeclaredFile;configuration:DeclaredFile;toolchain:DeclaredFile;releaseInputs:readonly DeclaredFile[]}>;
type Selection=Readonly<{root:string;graph:CargoCompilationGraphV1;recipe:Recipe}>;
type Projection=Readonly<{digest:string;closure:readonly string[];extents:Extents}>;
const validator=compileJsonSchemaSubset({...schema,$ref:"#/definitions/ReadSet"});
const limits=extentSchema.definitions.Policy.const,sha256=new RegExp(schema.definitions.Digest.pattern,"u");
const byPath=<T extends {path:string}>(a:T,b:T)=>compareUtf8PathsV1(a.path,b.path);
const digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
const inside=(path:string,parent:string)=>path.startsWith(parent+"/");
const parts=(path:string)=>path.split("/");
const names=(path:string):boolean=>path.length<=limits.maximumPathUnits&&parts(path).every(part=>part!==""&&!part.endsWith(".")&&!part.endsWith(" ")&&!/[\x00-\x1f\x7f\\:<>|"*?]/u.test(part));

/** 🧬️ Binds the exact resolved compiler plan and its selected source descriptors. */
export function releaseSourceGraphDigestV1(graph:CargoCompilationGraphV1):string{
 const units=graph.units.map(unit=>[unit.id,unit.planningDigest,unit.compilationDigest,unit.configurationDigest,unit.kind,unit.manifest,unit.entry,
  [unit.provenance.kind,unit.provenance.identity],unit.dependencies.map(edge=>JSON.stringify([edge.unit,edge.externName,edge.public,edge.noprelude])).sort(compareUtf8PathsV1),
  unit.sourceInputs.slice().sort(byPath).map(row=>[row.path,row.digest,row.bytes])] as const)
  .sort(([a],[b])=>compareUtf8PathsV1(a,b));
 return digest([graph.workspaceRoot,[...graph.roots].sort(compareUtf8PathsV1),units]);
}

/** 🗂️ Joins all declared source owners to one exact closed read-set projection. */
export function releaseSourceProjectionV1(selection:Selection,value:unknown):Projection|undefined{
 const {root,graph,recipe}=selection;
 if(!isAbsolute(root)||resolve(root)!==root||graph.workspaceRoot!==root||!sha256.test(recipe.digest)||!graph.roots.length||!graph.units.length||graph.units.length>schema.definitions.ReadSet.properties.units.maxItems)return;
 if(!value||typeof value!=="object")return;
 const candidate=value as Partial<ReadSet>;
 if(!Array.isArray(candidate.extents)||!Array.isArray(candidate.units)||candidate.extents.length>extentSchema.properties.entries.maxItems||candidate.units.length!==graph.units.length
  ||candidate.extents.reduce((total,row)=>total+(Array.isArray(row?.files)?row.files.length:0),0)>limits.maximumMembers
  ||candidate.units.reduce((total,row)=>total+(Array.isArray(row?.inputs)?row.inputs.length:0),0)>limits.maximumMembers*4
  ||graph.units.reduce((total,unit)=>total+unit.sourceInputs.length+unit.dependencies.length,0)>limits.maximumMembers*4
  ||recipe.releaseInputs.length>limits.maximumMembers)return;
 if(validator.validate(value).length)return;
 const evidence=value as ReadSet;
 if(evidence.graph!==releaseSourceGraphDigestV1(graph)||evidence.recipe!==recipe.digest)return;

 const relativePath=(path:string):string|undefined=>{
  if(!isAbsolute(path)||resolve(path)!==path)return;
  const at=relative(root,path).split(sep).join("/");
  if(!isAbsolute(at)&&names(at))return at;
 };
 const casePaths=new Map<string,string>();
 const portable=(path:string):boolean=>{
  if(!names(path))return false;
  let prefix="";
  for(const part of parts(path)){
   prefix+=(prefix?"/":"")+part;
   const folded=prefix.normalize("NFC").toLowerCase(),prior=casePaths.get(folded);
   if(prior!==undefined&&prior!==prefix)return false;
   casePaths.set(folded,prefix);
  }
  return true;
 };
 const files=new Map<string,string>(),extentPaths=new Map<string,Extents[number]>(),extents=evidence.extents.slice().sort(byPath);
 for(const extent of extents){
  if(!portable(extent.path)||extentPaths.has(extent.path)||extent.present!==(extent.files.length>0)
   ||extents.some(other=>other!==extent&&inside(extent.path,other.path)))return;
  extentPaths.set(extent.path,extent);
  for(const file of extent.files){
   if(!portable(file.path)||files.has(file.path)||(extent.kind==="file"?file.path!==extent.path:!inside(file.path,extent.path)))return;
   files.set(file.path,file.sha256);
  }
 }
 const required=[recipe.manifest,recipe.lock,recipe.configuration,recipe.toolchain,...recipe.releaseInputs];
 for(const {path,digest} of required){const at=relativePath(path);if(!at||files.get(at)!==digest)return;}
 const manifests=new Set(evidence.metadataManifests);
 if(!manifests.has(relativePath(recipe.manifest.path)!))return;
 for(const manifest of manifests)if(!files.has(manifest))return;
 const unitEvidence=new Map(evidence.units.map(row=>[row.id,row])),unitIds=new Set(graph.units.map(unit=>unit.id)),roots=new Set(graph.roots);
 if(unitEvidence.size!==graph.units.length||unitIds.size!==graph.units.length||graph.roots.some(id=>!unitIds.has(id))
  ||!graph.units.some(unit=>roots.has(unit.id)&&unit.provenance.kind==="workspace"&&unit.manifest===recipe.manifest.path))return;
 for(const unit of graph.units){
  const row=unitEvidence.get(unit.id);
  if(!row||unit.provenance.kind==="external-path"||unit.dependencies.some(edge=>!unitEvidence.has(edge.unit)))return;
  if(row.inputs.some(path=>!portable(path)||!extentPaths.has(path)&&!extents.some(extent=>extent.kind==="directory"&&inside(path,extent.path))))return;
  if(unit.provenance.kind!=="workspace")continue;
  const manifest=relativePath(unit.manifest),entry=relativePath(unit.entry);
  if(!manifest||!entry||!manifests.has(manifest)||!files.has(entry)||unit.sourceInputs.length===0)return;
  for(const input of unit.sourceInputs){
   const path=relativePath(input.path);
   if(!path||files.get(path)!==input.digest)return;
  }
 }
 const projection=extents.map(extent=>Object.freeze({path:extent.path,kind:extent.kind,present:extent.present,files:Object.freeze(extent.files.slice().sort(byPath).map(file=>Object.freeze({path:file.path,sha256:file.sha256,executable:file.executable})))}));
 const checksum=digest([evidence.graph,evidence.recipe,[...manifests].sort(compareUtf8PathsV1),projection,[...unitEvidence].sort(([a],[b])=>compareUtf8PathsV1(a,b)).map(([id,row])=>[id,[...row.inputs].sort(compareUtf8PathsV1),row.generated])]);
 return Object.freeze({digest:checksum,closure:Object.freeze(projection.filter(row=>row.present).map(row=>row.path)),extents:Object.freeze(projection)});
}

/** 🔒️ Compares two closed read sets from the original owner, then verifies their physical extent before returning the projection. */
export async function verifyReleaseSourceSelectionV1(selection:Selection,owner:Readonly<{physical:string;signal:AbortSignal;require():void;read():Promise<unknown>}>):Promise<Projection|undefined>{
 owner.signal.throwIfAborted();owner.require();
 const project=async()=>releaseSourceProjectionV1(selection,await owner.read());
 const candidate=await project();
 owner.signal.throwIfAborted();owner.require();
 if(!candidate)return;
 const confirmed=await project();
 owner.signal.throwIfAborted();owner.require();
 if(confirmed?.digest!==candidate.digest)return;
 return await comparePhysicalSourceExtentV1(selection.root,owner.physical,confirmed.extents,owner.signal,owner.require)?confirmed:undefined;
}
