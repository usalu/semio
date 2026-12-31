import {readFileSync} from "node:fs";
import {join} from "node:path";
import type {RemoteExecutionSidecarContextV1} from "../🧰️shared/🟦️.ts";

/** 🗄️ Whether this checkout is the group server: the parts that run only there are not even loaded elsewhere. */
function onHubV1(root:string):boolean{
 try{return (JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {originId?:string}).originId?.endsWith("-server")===true;}catch{return false;}
}

/** 🛡️ Runs the courier for new files, settles held saves on the hub and holds incomplete direct edits of this checkout while the resident `agent` role runs (the `health` role rests between its rounds, so it cannot hold them); its failure never stops the role that hosts it.
 * @see ../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts */
export async function changeGuardV1(context:RemoteExecutionSidecarContextV1):Promise<void>{
 void import("../../../../../🤝️shared-worktree/🧩️change-group/📮️courier/🎚️switch/🟦️.ts").then(async({courierModeV1})=>{if(courierModeV1(context.root)==="off")return;const{runCourierV1}=await import("../../../../../🤝️shared-worktree/🧩️change-group/📮️courier/🔌️adapters/🟦️.ts");await runCourierV1(context.root,context.signal,line=>context.write(`courier: ${line.en} / Kurier: ${line.de}`));}).catch(error=>context.write(`courier stopped: ${(error as Error).message} / Kurier beendet: ${(error as Error).message}`));
 if(onHubV1(context.root))void import("../../../../../🤝️shared-worktree/🧩️change-group/⚖️settle/🔌️adapters/🟦️.ts").then(({runSettleV1})=>runSettleV1(context.root,context.signal,line=>context.write(`settle: ${line.en} / Klärung: ${line.de}`))).catch(error=>context.write(`settle stopped: ${(error as Error).message} / Klärung beendet: ${(error as Error).message}`));
 if(onHubV1(context.root))void import("../../../../../🤝️shared-worktree/🧩️change-group/🛬️arrival/🔌️adapters/🟦️.ts").then(({runArrivalV1})=>runArrivalV1(context.root,context.signal,line=>context.write(`arrival: ${line.en} / Ankunft: ${line.de}`))).catch(error=>context.write(`arrival stopped: ${(error as Error).message} / Ankunft beendet: ${(error as Error).message}`));
 try{
  const say=(notice:Readonly<{line:Readonly<{en:string;de:string}>}>):void=>context.write(`change guard: ${notice.line.en} / Änderungswächter: ${notice.line.de}`);
  const{guardModeV1}=await import("../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🎚️switch/🟦️.ts");
  const mode=guardModeV1(context.root);
  if(mode==="off"||mode==="asked"){const guard=await import("../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts");guard.guardOffV1(context.root,say);if(mode==="asked")await(await import("../../../../../🤝️shared-worktree/🧩️change-group/✍️change/📮️request/🟦️.ts")).runChangeWishesV1(context.root,context.signal,line=>context.write(`change sets: ${line} / Änderungssätze: ${line}`));return;}
  const [{runGuardV1},{guardPortsV1},{typescriptFactsV1}]=await Promise.all([import("../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts"),import("../../../../../🤝️shared-worktree/🧩️change-group/🔌️adapters/🟦️.ts"),import("../../../../../🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts")]);
  if(process.platform==="linux"){context.write("change guard: not available on Linux yet (recursive watching) / Änderungswächter: unter Linux noch nicht verfügbar (rekursives Beobachten)");return;}
  const{journal,tools}=guardPortsV1(context.root);
  await runGuardV1(context.root,typescriptFactsV1,context.signal,say,journal,tools);
 }catch(error){context.write(`change guard stopped: ${(error as Error).message} / Änderungswächter beendet: ${(error as Error).message}`);}
}
