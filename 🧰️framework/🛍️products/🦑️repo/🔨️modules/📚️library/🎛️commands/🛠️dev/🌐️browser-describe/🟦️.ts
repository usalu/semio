import {isAbsolute} from "node:path";
import {browserArtifactRecordV1} from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧾️browser-artifact/🟦️.ts";
import {writeOwnedCommandOutputV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ArtifactPublicationOptions} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/📤️publication/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import placementSchema from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🧬️schema/🔣️.json" with {type:"json"};
import {compilerPlacementFromArgumentsV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📍️placement/🟦️.ts";

/** 🧩️ Admits a finite, unique set of authored component IDs for one release browser description. */
export function browserDescribeArgumentsV1(ids:readonly string[]):readonly string[]{
 const placement=compilerPlacementFromArgumentsV1(ids);
 const options=placement==="repository"?ids.filter(value=>value!==placementSchema.definitions.Protocol.const.flag):ids;
 const at=options.indexOf("--snapshot-root"),selected=at<0?options:options.slice(0,at),root=at<0?undefined:options[at+1];
 if(placement===null||validateJsonSchemaSubset(schema,selected).length || at>=0&&(at!==options.length-2||root===undefined||!isAbsolute(root)||validateJsonSchemaSubset(schema.definitions.snapshotRoot,root).length))throw Error("usage: dev browser-describe <plugin-id> [<plugin-id>…] [--snapshot-root <absolute-path>] [--compiler-placement=repository]");
 return Object.freeze(["describe",...selected,"--profile","release","--facet","browser",...(root===undefined?["--snapshot-sources"]:["--snapshot-root",root])]);
}

/** 🧾️ Reports the completed browser module generations observed from this command's publisher. */
export async function browserModulePublicationReportV1(build:(observe:NonNullable<ArtifactPublicationOptions["onPublished"]>)=>Promise<void>,maximumBytes:number,write:(text:string)=>Promise<void>):Promise<void>{
 const records=new Map<string,{text:string;bytes:number}>();
 let total=0;
 await build(async generation=>{
  const text=browserArtifactRecordV1(generation)+"\n",bytes=Buffer.byteLength(text);
  const next=total+bytes-(records.get(generation.path)?.bytes??0);
  if(next>maximumBytes)throw Error("Browser module publication receipt transport exceeded");
  records.set(generation.path,{text,bytes});
  total=next;
 });
 if(records.size)await write([...records.keys()].sort().map(path=>records.get(path)!.text).join(""));
}

/** 📦️ Invokes the existing component owner under the caller’s original invocation. */
export async function describeBrowserComponentsV1(root:string,workspace:string,invocation:ScriptInvocation,ids:readonly string[],onPublished?:ArtifactPublicationOptions["onPublished"]):Promise<void>{
 const args=browserDescribeArgumentsV1(ids),{ComponentsScript}=await import("../../🚀️release/🟦️.ts");
 const components=new ComponentsScript(root,workspace,invocation);
 if(onPublished)return components.run([...args],onPublished);
 const maximumBytes=readNativeCallerAuthorityV1(invocation.capabilities).transport.maximumBytes;
 await browserModulePublicationReportV1(
  observe=>components.run([...args],undefined,observe),
  maximumBytes,
  text=>writeOwnedCommandOutputV1(process.stdout,text,scriptCompilerAdmissionControlV1(invocation,"browser-describe:artifact-receipt",0)),
 );
}
