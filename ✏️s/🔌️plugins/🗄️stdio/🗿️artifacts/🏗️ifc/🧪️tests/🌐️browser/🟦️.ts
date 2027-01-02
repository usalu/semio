import { runTwoHumanCli } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts";
import { inspectOpenedSharedCheckpointV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔍️checkpoint/ui.ts";
import { checkScriptInvocation, type ScriptInvocation } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
/** 🧭️ Requires an explicit native kind, locale and output location. */
export function validateIfcCheckpointArgumentsV1(segments:readonly string[]):void {
 for(const flag of ["--hub","--serve","--kinds","--locale","--out"]){
  const indices=segments.flatMap((value,index)=>value===flag?[index]:[]);
  if(indices.length!==1||!segments[indices[0]!+1]||segments[indices[0]!+1]!.startsWith("--"))throw Error("Missing or repeated "+flag);
 }
 const kinds=segments[segments.indexOf("--kinds")+1]!;
 const locale=segments[segments.indexOf("--locale")+1]!;
 if(kinds.includes(",")||!kinds.trim()||!["en","de"].includes(locale))throw Error("Expected one native kind and an explicit locale");
}
/** 🔎️ Runs the authenticated two-editor checkpoint check through the owned browser lifecycle. */
export async function runIfcSharedCheckpointV1(invocation:ScriptInvocation,repoRoot:string,segments:readonly string[]):Promise<void>{
 checkScriptInvocation(invocation);invocation.control.signal.throwIfAborted();validateIfcCheckpointArgumentsV1(segments);
 await runTwoHumanCli(invocation,repoRoot,"",segments,{required:["shared-checkpoint"],run:inspectOpenedSharedCheckpointV1});
}
