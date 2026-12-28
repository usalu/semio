import {isAbsolute} from "node:path";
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

/** 📦️ Invokes the existing component owner under the caller’s original invocation. */
export async function describeBrowserComponentsV1(root:string,workspace:string,invocation:ScriptInvocation,ids:readonly string[],onPublished?:ArtifactPublicationOptions["onPublished"]):Promise<void>{
 const args=browserDescribeArgumentsV1(ids),{ComponentsScript}=await import("../../🚀️release/🟦️.ts");
 await new ComponentsScript(root,workspace,invocation).run([...args],onPublished);
}
