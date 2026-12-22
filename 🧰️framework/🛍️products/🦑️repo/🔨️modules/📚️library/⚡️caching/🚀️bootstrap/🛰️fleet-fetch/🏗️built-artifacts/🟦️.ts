import {createHash} from "node:crypto";
import {chmodSync,constants,existsSync,readFileSync} from "node:fs";
import {copyFile,lstat,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {stageVerifiedArtifactsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/🟦️.ts";
import {readArtifactPublicationManifestV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/📤️publication/📋️manifest/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {FleetFetchContextV1} from "../🟦️.ts";
import {fleetSetupOutputV1,type SetupHostV1,type SetupKindV1,type SetupOutcomeV1} from "../🧰️setup/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏗️ The authored names, limits and kinds of fleet-shared built artifacts.
 * @see ./🧬️schema/🔣️.json */
export const BUILT_ARTIFACTS_POLICY_V1=schema.definitions.Policy.const;
const policy=BUILT_ARTIFACTS_POLICY_V1,texts=schema.definitions.Texts.const;

/** 🏷️ What is shared: the native repo executable with its release receipt, or the output members of one release job. */
export type BuiltArtifactsKindV1=keyof typeof policy.kinds;

/** 📜️ The manifest that travels with every shared output and is verified after a restore. */
export type BuiltArtifactsManifestV1=Readonly<{version:1;kind:BuiltArtifactsKindV1;name:string;sourceClosure:string;identity:string;artifacts:readonly Readonly<{path:string;sha256:string;bytes:number}>[]}>;

/** 🏛️ Who owns the directory the artifacts live in: the publication that owner, lease directory and control stand for. Every file of a shared build, its manifest included, is published through it, so a restored folder and a built folder carry the same ownership marker. */
export type BuiltArtifactsPublicationV1=Readonly<{owner:string;leaseDirectory:string;control?:ResourceLeaseControl}>;

/** 🧾️ One shared build: its kind and name, the digest of its source closure, the identity of the toolchain, where its artifacts live and the ones that must stay executable. */
export type BuiltArtifactsRequestV1=Readonly<{kind:BuiltArtifactsKindV1;name:string;sourceClosure:string;identity:string;base:string;artifacts:readonly string[];executables?:readonly string[];publication?:BuiltArtifactsPublicationV1;context:FleetFetchContextV1;environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1;verifyArtifact?:(base:string)=>boolean|Promise<boolean>;publishOnly?:boolean}>;

const sha256=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");

/** 🗣️ Renders one text in the language of the environment; without a resolvable language both languages are printed. */
export function builtArtifactsTextV1(name:keyof typeof texts,values:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const row=texts[name] as Readonly<{en:string;de:string}>,fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,key:string)=>values[key]??`{${key}}`),language=environment.SEMIO_LANGUAGE;
 return language==="de"?fill(row.de):language==="en"?fill(row.en):`${fill(row.en)} / ${fill(row.de)}`;
}

/** 🔑️ The real inputs of a shared build: kind, name, source closure and toolchain identity, nothing of the machine. */
export function builtArtifactsInputsV1(request:Pick<BuiltArtifactsRequestV1,"kind"|"name"|"sourceClosure"|"identity">):Readonly<Record<string,string>>{
 return Object.freeze({kind:request.kind,name:request.name,sourceClosure:request.sourceClosure,identity:request.identity});
}

/** 🪪️ The identity of the compiler inputs that no source closure covers (the pinned toolchain, the cargo configuration): the digest of the listed files of `root` in the given order, `absent` for a missing one. Equal on every machine that holds equal files. */
export function builtArtifactsIdentityV1(root:string,files:readonly string[]):string{
 return createHash("sha256").update(JSON.stringify(files.map(file=>[file,existsSync(join(root,file))?sha256(readFileSync(join(root,file))):"absent"]))).digest("hex");
}

/** 📖️ Reads the manifest of a base directory; `undefined` when it is absent, oversized, malformed or not of the schema. */
export async function readBuiltArtifactsManifestV1(base:string):Promise<BuiltArtifactsManifestV1|undefined>{
 try{
  const bytes=await readFile(join(base,policy.manifestName));
  if(bytes.length>policy.maximumManifestBytes)return undefined;
  const value=JSON.parse(bytes.toString("utf8")) as unknown;
  return validateJsonSchemaSubset(schema.definitions.Manifest,value,schema).length===0?value as BuiltArtifactsManifestV1:undefined;
 }catch{return undefined;}
}

/** ✍️ Writes the manifest of the artifacts as they lie on disk now. */
export async function writeBuiltArtifactsManifestV1(request:Pick<BuiltArtifactsRequestV1,"kind"|"name"|"sourceClosure"|"identity"|"base"|"artifacts">):Promise<BuiltArtifactsManifestV1>{
 const artifacts=[];
 for(const path of request.artifacts){const bytes=await readFile(join(request.base,...path.split("/")));artifacts.push({path,sha256:sha256(bytes),bytes:bytes.length});}
 const manifest:BuiltArtifactsManifestV1={version:1,kind:request.kind,name:request.name,sourceClosure:request.sourceClosure,identity:request.identity,artifacts};
 await writeFile(join(request.base,policy.manifestName),JSON.stringify(manifest)+"\n");
 return manifest;
}

/** 🏛️ Whether `base` is a directory of the publication `owner` that lists exactly the artifacts and the manifest of a shared build. */
export async function builtArtifactsOwnedV1(base:string,owner:string,artifacts:readonly string[]):Promise<boolean>{
 try{
  const marker=await readArtifactPublicationManifestV1(resolve(base),{signal:new AbortController().signal});
  return marker.owner===owner&&[...marker.files].sort().join("\n")===[...artifacts,policy.manifestName].sort().join("\n");
 }catch{return false;}
}

/** 📤️ Publishes the artifacts and the manifest found in `from` (default: `base` itself, copied beside it first because the publication refuses sources inside its destination) into `base` through the artifact publication: the directory gets its ownership marker, whatever put the bytes there before (a restore of the fleet, a release install). */
export async function publishBuiltArtifactsV1(request:Pick<BuiltArtifactsRequestV1,"base"|"artifacts"|"publication">&Readonly<{from?:string}>):Promise<void>{
 const publication=request.publication;if(publication===undefined)return;
 const names=[...request.artifacts,policy.manifestName],scratch=request.from===undefined?await mkdtemp(join(dirname(request.base),".publish-")):undefined,source=request.from??scratch!;
 try{
  const files=new Map<string,string>(),digests=new Map<string,string>();
  for(const name of names){
   const path=join(source,...name.split("/"));
   if(scratch!==undefined)await copyFile(join(request.base,...name.split("/")),path,constants.COPYFILE_FICLONE);
   files.set(name,path);digests.set(name,sha256(await readFile(path)));
  }
  await stageVerifiedArtifactsV1(request.base,publication.owner,files,digests,{leaseDirectory:publication.leaseDirectory,...publication.control===undefined?{}:{control:publication.control}});
 }finally{if(scratch!==undefined)await rm(scratch,{recursive:true,force:true});}
}

/** 🔬️ Why the artifacts on disk are not the shared build the request names, or `undefined` when they are: the manifest must carry the same kind, name, source closure and identity, list exactly the requested artifacts and every file must hold its digest and size. */
export async function builtArtifactsMismatchV1(request:Pick<BuiltArtifactsRequestV1,"kind"|"name"|"sourceClosure"|"identity"|"base"|"artifacts">):Promise<string|undefined>{
 const manifest=await readBuiltArtifactsManifestV1(request.base);
 if(manifest===undefined)return "manifest";
 if(manifest.kind!==request.kind||manifest.name!==request.name)return "name";
 if(manifest.sourceClosure!==request.sourceClosure)return "source-closure";
 if(manifest.identity!==request.identity)return "identity";
 if(manifest.artifacts.map(row=>row.path).join("\n")!==[...request.artifacts].join("\n"))return "artifacts";
 for(const row of manifest.artifacts){
  try{
   const path=join(request.base,...row.path.split("/")),facts=await lstat(path);
   if(!facts.isFile()||facts.size!==row.bytes||sha256(await readFile(path))!==row.sha256)return row.path;
  }catch{return row.path;}
 }
 return undefined;
}

/** 🛰️ Shares one build through the fleet: when the artifacts of this source closure and toolchain are on disk and match their manifest nothing happens; otherwise the record of the fleet for this closure is restored (digests, signature and manifest verified, executables marked) and nothing compiles here; otherwise exactly one machine runs `build` and the finished artifacts and their manifest are published for every other machine. A broken fleet, a rejected restore or a missing store end in the plain local `build`.
 * @see ../🧰️setup/🟦️.ts */
export async function shareBuiltArtifactsV1(request:BuiltArtifactsRequestV1,build:()=>Promise<void>):Promise<SetupOutcomeV1>{
 const environment=request.environment??process.env,roots=[...request.artifacts,policy.manifestName];
 const allowed=async(base=request.base)=>request.verifyArtifact===undefined||await request.verifyArtifact(base);
 const executable=(base:string)=>{if(process.platform!=="win32")for(const path of request.executables??[])chmodSync(join(base,...path.split("/")),0o755);};
 const outcome=await fleetSetupOutputV1(request.context,{task:`${policy.taskPrefix}:${request.kind}:${request.name}`,inputs:builtArtifactsInputsV1(request),kind:policy.kinds[request.kind] as SetupKindV1,base:request.base,roots},async()=>{
  await build();
  if(!await allowed())throw Error(builtArtifactsTextV1("mismatch",{name:request.name,reason:"signature"},environment));
  await writeBuiltArtifactsManifestV1(request);
  await publishBuiltArtifactsV1(request);
 },{
  environment,...request.host===undefined?{}:{host:request.host},...request.say===undefined?{}:{say:request.say},
  ...request.publishOnly?{publishOnly:true}:{},
  ready:async()=>await builtArtifactsMismatchV1(request)===undefined&&(request.publication===undefined||await builtArtifactsOwnedV1(request.base,request.publication.owner,request.artifacts))&&await allowed(),
  verifyStaged:async staged=>{
   executable(staged);
   const reason=await builtArtifactsMismatchV1({...request,base:staged})??(await allowed(staged)?undefined:"signature");
   if(reason!==undefined){request.say?.(builtArtifactsTextV1("mismatch",{name:request.name,reason},environment));return false;}
   return true;
  },
  verify:async()=>{
   executable(request.base);
   const reason=await builtArtifactsMismatchV1(request);
   if(reason!==undefined){request.say?.(builtArtifactsTextV1("mismatch",{name:request.name,reason},environment));return false;}
   await publishBuiltArtifactsV1(request);
   executable(request.base);
   return true;
  },
 });
 if(outcome.source==="present")request.say?.(builtArtifactsTextV1("present",{name:request.name,closure:request.sourceClosure.slice(0,12)},environment));
 return outcome;
}

/** 🤝️ What a release node asks of the fleet: take its output members, keyed by the digest of its phase key, into `base`; offer them after the node succeeded. A restore never publishes. */
export type FleetNodeShareV1=Readonly<{restore(id:string,keySha256:string,members:readonly string[],base:string):Promise<boolean>;offer(id:string,keySha256:string,members:readonly string[],base:string):Promise<boolean>}>;

class RestoreOnlyV1 extends Error{}

/** 🧺️ The fleet side of the resumable release nodes: `restore` places the output members recorded for a phase key (and refuses to build or publish anything), `offer` publishes the members that a node just built under its phase key. The key is machine independent, so every machine of the class that reaches the same key restores what one machine built. */
export function fleetNodeShareV1(context:FleetFetchContextV1,options:Readonly<{environment?:Readonly<Record<string,string|undefined>>;say?:(line:string)=>void;host?:SetupHostV1}>={}):FleetNodeShareV1{
 const run=(id:string,keySha256:string,members:readonly string[],base:string,build:()=>Promise<void>):Promise<SetupOutcomeV1>=>fleetSetupOutputV1(context,{task:`${policy.nodeTaskPrefix}:${id}`,inputs:{keySha256},kind:policy.kinds["release-node"] as SetupKindV1,base,roots:members},build,{
  ...options.environment===undefined?{}:{environment:options.environment},...options.host===undefined?{}:{host:options.host},say:options.say??(()=>{}),
 });
 return Object.freeze({
  async restore(id,keySha256,members,base){
   try{return (await run(id,keySha256,members,base,async()=>{throw new RestoreOnlyV1();})).source==="restored";}
   catch(error){if(error instanceof RestoreOnlyV1)return false;throw error;}
  },
  async offer(id,keySha256,members,base){
   const outcome=await run(id,keySha256,members,base,async()=>{});
   return outcome.published||outcome.source==="restored";
  },
 });
}
