import {mkdir,readFile,rename,writeFile} from "node:fs/promises";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {cargoDepInfoResolvedSourcesV1,cargoDepInfoSourcesV1,type CargoProvenanceV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧾️ The policy of the native inputs of a release (`Protocol` of the schema). */
export const NATIVE_INPUTS_POLICY_V1=schema.definitions.Protocol.const;

/** 🧾️ `native-inputs.json` (`NativeInputs` of the native publication schema): the source cut of the build, the root-relative paths of every file it read and their digest over the built tree.
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🔄️native/🧬️schema/🔣️.json `NativeInputs` */
export type NativeInputsV1=Readonly<{version:1;source:string;inputs:readonly string[];digest:string}>;

/** 🔌️ The two calls of the readiness sidecar that own the record and its digest (`readyNativeInputRecordV1`, `readyNativeInputDigestV1`).
 * @see ../../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts */
export type ReadyNativeInputsV1=Readonly<{
 record:(input:Readonly<{root:string;source:string;sources:readonly string[]}>)=>NativeInputsV1;
 digest:(tree:string,inputs:readonly string[])=>string;
}>;

/** 🔌️ Loads the readiness sidecar's record and digest of native inputs; `undefined` while the sidecar does not offer them, so nothing is adopted and no inputs are written rather than a guessed digest. */
export async function loadReadyNativeInputsV1():Promise<ReadyNativeInputsV1|undefined>{
 const module:Record<string,unknown>=await import("../../../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🦀️native-source/🟦️.ts").catch(()=>({}));
 const record=module.readyNativeInputRecordV1,digest=module.readyNativeInputDigestV1;
 return typeof record==="function"&&typeof digest==="function"?Object.freeze({record:record as ReadyNativeInputsV1["record"],digest:digest as ReadyNativeInputsV1["digest"]}):undefined;
}

const digestPattern=/^[a-f0-9]{64}$/u;

/** 🔎️ The native inputs of a text, `undefined` unless it is exactly the closed shape: version 1, a source digest, sorted unique root-relative `/` paths and a digest. */
export function readNativeInputsV1(text:string):NativeInputsV1|undefined{
 let value:unknown;
 try{value=JSON.parse(text);}catch{return undefined;}
 if(value===null||typeof value!=="object"||Array.isArray(value))return undefined;
 const row=value as Record<string,unknown>,keys=["version","source","inputs","digest"];
 if(Object.keys(row).length!==keys.length||!keys.every(key=>Object.hasOwn(row,key))||row.version!==1||typeof row.source!=="string"||!digestPattern.test(row.source)||typeof row.digest!=="string"||!digestPattern.test(row.digest)||!Array.isArray(row.inputs)||row.inputs.length===0)return undefined;
 const inputs=row.inputs as unknown[];
 const valid=inputs.every((path,index)=>typeof path==="string"&&path.length>0&&path.length<=1024&&!path.startsWith("/")&&!path.includes("\\")&&!path.split("/").some(part=>part===""||part==="."||part==="..")&&(index===0||(inputs[index-1] as string)<path));
 return valid?Object.freeze({version:1,source:row.source,inputs:Object.freeze([...inputs as string[]]),digest:row.digest}):undefined;
}

/** 📦️ The root directory of a package of a local path source from its Cargo package id (`path+file:///…#…` or the older `name version (path+file:///…)`), `undefined` for any other source.
 * @see https://doc.rust-lang.org/cargo/reference/pkgid-spec.html */
export function cargoPackageRootV1(packageId:string):string|undefined{
 const url=packageId.startsWith("path+file://")?packageId.slice(5).split("#")[0]:/\(path\+(file:\/\/[^)#]+)\)$/u.exec(packageId)?.[1];
 if(url===undefined)return undefined;
 try{return fileURLToPath(url);}catch{return undefined;}
}

/** 🧮️ The absolute paths a build read (`SourcesCase` of the fixture): the prerequisites of every dep-info text resolved against its base directory and every `rerun-if-changed` path of a build script output resolved against the root of its package, sorted and unique.
 * @see ./🧪️tests/🔣️.json */
export function nativeInputSourcesV1(depInfo:readonly Readonly<{base:string;text:string}>[],scripts:readonly Readonly<{packageRoot:string;output:string}>[]):readonly string[]{
 const found=new Set<string>();
 for(const row of depInfo)for(const source of cargoDepInfoSourcesV1(row.text))found.add(resolve(row.base,source));
 for(const script of scripts)for(const line of script.output.split(/\r?\n/u)){
  const prefix=NATIVE_INPUTS_POLICY_V1.rerunPrefixes.find(candidate=>line.startsWith(candidate));
  const path=prefix===undefined?"":line.slice(prefix.length).trim();
  if(path!=="")found.add(isAbsolute(path)?resolve(path):resolve(script.packageRoot,path));
 }
 return Object.freeze([...found].sort());
}

/** 🏭️ The absolute paths a compiler-partition build read, from its Cargo provenance: every unit's dep-info (resolved by its base directory) and the output of every executed build script of a local package (`<out_dir>/../output`, read by `readOutput`). Throws when an output cannot be read: a release whose inputs are unknown is never offered for adoption. */
export async function provenanceInputSourcesV1(provenance:Pick<CargoProvenanceV1,"units"|"buildScripts">,readOutput:(path:string)=>Promise<string>):Promise<readonly string[]>{
 const units=provenance.units.flatMap(unit=>unit.depInfo.filter(dep=>dep.baseDirectory!==null).flatMap(dep=>cargoDepInfoResolvedSourcesV1(dep)));
 const scripts:{packageRoot:string;output:string}[]=[];
 for(const row of provenance.buildScripts){
  const root=typeof row.package_id==="string"?cargoPackageRootV1(row.package_id):undefined;
  if(root===undefined||typeof row.out_dir!=="string"||!isAbsolute(row.out_dir))continue;
  scripts.push({packageRoot:root,output:await readOutput(join(dirname(row.out_dir),NATIVE_INPUTS_POLICY_V1.buildScriptOutput))});
 }
 return Object.freeze([...new Set([...units,...nativeInputSourcesV1([],scripts)])].sort());
}

/** 🛟️ The absolute paths a native fallback build read: the dep-info Cargo writes beside each named executable (`<name>.d`, every local unit and the `rerun-if-changed` paths of their build scripts), looked up in the fallback directories of the policy. Throws when one is missing. */
export async function fallbackInputSourcesV1(directory:string,names:readonly string[],root:string):Promise<readonly string[]>{
 const rows:{base:string;text:string}[]=[];
 for(const name of names){
  let text:string|undefined;
  for(const segments of NATIVE_INPUTS_POLICY_V1.fallbackDirectories){
   text=await readFile(join(directory,...segments,name+NATIVE_INPUTS_POLICY_V1.artifactDepInfo),"utf8").catch(()=>undefined);
   if(text!==undefined)break;
  }
  if(text===undefined||text.length>NATIVE_INPUTS_POLICY_V1.maximumDepInfoBytes)throw Error(`${NATIVE_INPUTS_POLICY_V1.refused.en}: ${name}${NATIVE_INPUTS_POLICY_V1.artifactDepInfo} / ${NATIVE_INPUTS_POLICY_V1.refused.de}: ${name}${NATIVE_INPUTS_POLICY_V1.artifactDepInfo}`);
  rows.push({base:root,text});
 }
 return nativeInputSourcesV1(rows,[]);
}

/** 🧾️ Records the native inputs of the release just published to the output of `binary` (its receipt names the digest of the signed binary and the source cut `root` was frozen as): never fails the release; a release whose inputs cannot be recorded is said in both languages and stays without adoption. Resolves the recorded file. */
export async function recordReleaseInputsV1(options:Readonly<{root:string;binary:string;receipt:string;sources:()=>Promise<readonly string[]>;say:(line:string)=>void;ready?:ReadyNativeInputsV1}>):Promise<string|undefined>{
 const unrecorded=(reason:string)=>{options.say((["en","de"] as const).map(language=>NATIVE_INPUTS_POLICY_V1.unrecorded[language].replace("{reason}",reason)).join(" / "));return undefined;};
 try{
  const facts=JSON.parse(await readFile(options.receipt,"utf8")) as {source?:unknown;binary?:{sha256?:unknown}};
  if(typeof facts.source!=="string"||typeof facts.binary?.sha256!=="string"||!digestPattern.test(facts.binary.sha256))return unrecorded("receipt");
  const written=await writeNativeInputsV1({root:options.root,source:facts.source,sources:await options.sources(),file:nativeInputsFileV1(options.binary,facts.binary.sha256),...options.ready===undefined?{}:{ready:options.ready}});
  return written??unrecorded("readiness");
 }catch(error){return unrecorded(String((error as Error)?.message??error).slice(0,200));}
}

/** 🗂️ Where the native inputs of the binary with `digest` at `binary` are recorded: beside the release output, keyed by the digest, because the output folder belongs to the artifact publication and holds nothing but its files. */
export function nativeInputsFileV1(binary:string,digest:string):string{return join(dirname(dirname(binary)),NATIVE_INPUTS_POLICY_V1.directory,digest+".json");}

/** 📖️ The native inputs recorded for the binary with `digest` at `binary`, `undefined` when none are recorded or they are not of the shape. */
export async function readNativeInputsFileV1(binary:string,digest:string):Promise<NativeInputsV1|undefined>{
 const text=await readFile(nativeInputsFileV1(binary,digest),"utf8").catch(()=>undefined);
 return text===undefined?undefined:readNativeInputsV1(text);
}

/** ✍️ Writes the native inputs of the build of `source` (the digest of its frozen cut `root`) to `file` by a temporary file and a rename, through the sidecar's record; resolves the path, or `undefined` while the sidecar offers no record. */
export async function writeNativeInputsV1(options:Readonly<{root:string;source:string;sources:readonly string[];file:string;ready?:ReadyNativeInputsV1}>):Promise<string|undefined>{
 const ready=options.ready??await loadReadyNativeInputsV1();
 if(ready===undefined)return undefined;
 const record=ready.record({root:options.root,source:options.source,sources:options.sources}),text=JSON.stringify(record)+"\n",checked=readNativeInputsV1(text);
 if(checked===undefined||checked.source!==options.source)throw Error(`${NATIVE_INPUTS_POLICY_V1.foreign.en} / ${NATIVE_INPUTS_POLICY_V1.foreign.de}`);
 const target=options.file,temporary=`${target}.${process.pid}.tmp`;
 await mkdir(dirname(target),{recursive:true});
 await writeFile(temporary,text,{flag:"w"});
 await rename(temporary,target);
 return target;
}
