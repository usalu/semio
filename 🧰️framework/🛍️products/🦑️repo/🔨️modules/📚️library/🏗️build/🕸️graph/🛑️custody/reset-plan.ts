import {join} from "node:path";
import type {ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type {ResourceLeaseControl} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {BUILD_GRAPH_RESET_SCHEMA_PATH_V1} from "../📜️contract/🟦️.ts";
import {graphDeclarationV1} from "../🔐️authority/🟦️.ts";
import type {BuildGraphInvalidationInventoryV1} from "../📋️model/🟦️.ts";
import {GENERATION_POLICY_V1,readGenerationPointerV1,type GenerationFilePortV1} from "../🕰️generations/🟨️.mjs";
import {message,project,worker} from "../🔍️projection/👓️reader/🟦️.ts";

/** ♻️ Projects the captured inventory and generation under the reset writer already held by the invocation. */
export async function nativeGraphResetPlanV1(root:string, generations:string, files:Pick<GenerationFilePortV1,"read">, inventory:BuildGraphInvalidationInventoryV1, original:ScriptInvocation, control:ResourceLeaseControl) {
 if(process.env[worker.resetPlanEnvironment]!=="1")return undefined;
 const bytes=await files.read(join(generations,GENERATION_POLICY_V1.pointer));
 const pointer=bytes?readGenerationPointerV1(bytes):null;
 const contract=graphDeclarationV1(BUILD_GRAPH_RESET_SCHEMA_PATH_V1.slice("../".length));
 const answer=await project(root,{version:1,operation:"reset-plan",contract,inventory,pointer},original,control);
 if(!answer)return undefined;
 const plan=answer.plan as {selected:unknown;pointer:unknown}|undefined;
 if(!plan||!Array.isArray(plan.selected))throw Error(message);
 const names=new Set(inventory.entries.map(entry=>entry.name));
 const selected:string[]=[];
 for(const name of plan.selected){
  if(typeof name!=="string"||!names.delete(name))throw Error(message);
  selected.push(name);
 }
 const next=readGenerationPointerV1(Buffer.from(JSON.stringify(plan.pointer)));
 if(next.generation!==(pointer?.generation??-1)+1||next.manifest!==null||next.parent!==(pointer?.manifest??null)||next.reason!=="reset")throw Error(message);
 return {selected,expected:{generation:next.generation-1,manifest:next.parent}};
}
