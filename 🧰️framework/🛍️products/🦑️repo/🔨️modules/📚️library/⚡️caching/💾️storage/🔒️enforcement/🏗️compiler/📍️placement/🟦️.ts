import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {readIssuedScriptProcessEnvelopeV1,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

/** 📍️ Reads the closed compiler placement option from the owned argument prefix. */
export function compilerPlacementFromArgumentsV1(args:readonly string[]):"registered"|"repository"|null{
 const boundary=args.indexOf("--"),rows=args.slice(0,boundary<0?undefined:boundary).filter(value=>value.startsWith(schema.definitions.Protocol.const.prefix));
 return rows.length===0?"registered":rows.length===1&&rows[0]===schema.definitions.Protocol.const.flag?"repository":null;
}

/** 🔏️ Admits repository placement only from the actual issued Repo launch. */
export async function issuedCompilerPlacementV1(workspace:string,invocation:ScriptInvocation):Promise<"registered"|"repository">{
 const args=(readIssuedScriptProcessEnvelopeV1(invocation).capabilities as {arguments?:readonly string[]}).arguments;
 if(!Array.isArray(args))return "registered";
 const placement=compilerPlacementFromArgumentsV1(args);if(placement===null)throw Error("Exact compiler placement required");
 if(placement==="repository"){if(args[0]!=="repo")throw Error("Original Repo compiler placement required");const {readOwnedBuildInvocationV1}=await import("../../../../../🏗️build/📥️caller/🟦️.ts");readOwnedBuildInvocationV1(workspace,invocation,args.slice(1));}
 return placement;
}
