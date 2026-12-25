import {constants} from "node:fs";
import {lstat,open} from "node:fs/promises";
import {dirname,isAbsolute,join,relative,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {buildSourceClosureContentsV1,captureBuildSourceClosureV1,requireAdmittedBuildSourceBytesV1} from "../../../../../📥️source/🔏️closure/🟦️.ts";
import {physicalSourceOriginV1} from "../../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {requireIssuedResourceControlInvocationV1,withScriptInvocationSignalV1,type ScriptInvocation} from "@semio-tech/process/routing";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "@semio-tech/process/leases";

export type ProcessReadinessSourceV1=Readonly<{entry:string;files:readonly Readonly<{path:string;sha256:string}>[]}>;
const maximumFileBytes=4194304,maximumSourceBytes=67108864;
function entryOf(root:string):string{
 const meta=import.meta as ImportMeta&{semioPhysicalSourceURL?:string},origin=physicalSourceOriginV1(import.meta.url,meta.semioPhysicalSourceURL),entry=relative(root,fileURLToPath(new URL("./🏠️local.ts",origin))).replaceAll("\\","/");
 if(!entry||entry.startsWith("../")||isAbsolute(entry))throw Error("Original readiness publisher source required");return entry;
}
function sourcePath(root:string,path:string):string{
 if(!path||path.length>256||path.startsWith("/")||/[:\\\0]/u.test(path)||path.split("/").some(row=>!row||row==="."||row===".."))throw Error("Canonical readiness source path required");
 const value=resolve(root,...path.split("/"));if(!value.startsWith(root+"/")&&!value.startsWith(root+"\\"))throw Error("Readiness source escaped its root");return value;
}
/** 🔎️ Rechecks each signed canonical source image without following links or accepting a changed file during its read. */
export async function requireProcessReadinessSourceV1(root:string,source:ProcessReadinessSourceV1,signal:AbortSignal):Promise<void>{
 if(!isAbsolute(root)||resolve(root)!==root||!source||source.entry!==entryOf(root)||!Array.isArray(source.files)||source.files.length<1||source.files.length>16384)throw Error("Exact readiness source closure required");
 let previous="",total=0,found=false;
 for(const row of source.files){signal.throwIfAborted();if(!row||Object.keys(row).sort().join(",")!=="path,sha256"||typeof row.path!=="string"||!/^[a-f0-9]{64}$/u.test(row.sha256)||previous&&Buffer.compare(Buffer.from(previous),Buffer.from(row.path))>=0)throw Error("Canonical readiness source rows required");previous=row.path;found||=row.path===source.entry;const path=sourcePath(root,row.path),parents:{path:string;dev:bigint;ino:bigint}[]=[];
  for(let parent=dirname(path);;parent=dirname(parent)){const stat=await lstat(parent,{bigint:true});signal.throwIfAborted();if(!stat.isDirectory()||stat.isSymbolicLink())throw Error("Readiness source ancestry required");parents.push({path:parent,dev:stat.dev,ino:stat.ino});if(parent===root)break;if(dirname(parent)===parent)throw Error("Readiness source escaped root");}
  const file=await open(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));try{const before=await file.stat({bigint:true});if(!before.isFile()||before.size>BigInt(maximumFileBytes)||(total+=Number(before.size))>maximumSourceBytes)throw Error("Bounded readiness source required");const bytes=await file.readFile(),after=await file.stat({bigint:true}),named=await lstat(path,{bigint:true});signal.throwIfAborted();if(named.isSymbolicLink()||["dev","ino","size","mtimeNs","ctimeNs"].some(key=>before[key as keyof typeof before]!==after[key as keyof typeof after]||before[key as keyof typeof before]!==named[key as keyof typeof named])||bytes.length!==Number(before.size)||createHash("sha256").update(bytes).digest("hex")!==row.sha256)throw Error("Readiness source changed");for(const parent of parents){const current=await lstat(parent.path,{bigint:true});if(!current.isDirectory()||current.isSymbolicLink()||current.dev!==parent.dev||current.ino!==parent.ino)throw Error("Readiness source ancestry changed");}}finally{await file.close();}
 }
 if(!found)throw Error("Readiness publisher source missing");signal.throwIfAborted();
}
/** 📸️ Binds the publisher closure to the bytes actually admitted by the evaluated build loader. */
export async function captureProcessReadinessSourceV1(root:string,invocation:ScriptInvocation,control:ResourceLeaseControl):Promise<ProcessReadinessSourceV1>{
 requireIssuedResourceControlInvocationV1(control,invocation);checkResourceLeaseControl(control);const entry=entryOf(root),snapshot=await withScriptInvocationSignalV1(invocation,control.signal,issued=>captureBuildSourceClosureV1(root,entry,issued));
 const contents=buildSourceClosureContentsV1(snapshot);
 for(const row of snapshot.files){checkResourceLeaseControl(control);const bytes=contents?.get(row.sha256);if(!bytes)throw Error("Captured readiness source bytes required");if(Object.values(row.imports).some(target=>target.startsWith("installed:")))throw Error("Readiness source external binding unavailable");requireAdmittedBuildSourceBytesV1(root,join(root,...row.path.split("/")),Buffer.from(bytes),invocation);}
 const source=Object.freeze({entry,files:Object.freeze(snapshot.files.map(row=>Object.freeze({path:row.path,sha256:row.sha256})))});await requireProcessReadinessSourceV1(root,source,control.signal);checkResourceLeaseControl(control);return source;
}
