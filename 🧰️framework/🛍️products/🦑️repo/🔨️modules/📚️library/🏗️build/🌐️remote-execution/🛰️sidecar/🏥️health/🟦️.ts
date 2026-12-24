import {healthMachineV1,healthRealPortsV1,type HealthMachineV1} from "../../../🏥️compile-health/⌨️command/🟦️.ts";
import {healthWatchV1,type HealthRoundPortsV1} from "../../../🏥️compile-health/🏃️round/🟦️.ts";
import {sleep,type RemoteExecutionSidecarContextV1} from "../🧰️shared/🟦️.ts";

/** ⏲️ How long the role waits before it asks again for a fleet store that did not answer or does not exist. */
export const HEALTH_SIDECAR_RETRY_MILLISECONDS_V1=600_000;

/** 🔌️ The seams of the role; tests replace them. */
export type HealthSidecarPortsV1=Readonly<{guard?:(context:RemoteExecutionSidecarContextV1)=>Promise<void>;machine?:()=>Promise<HealthMachineV1|undefined>;watch?:(request:Readonly<{root:string;origin:string;store:string}>,ports:HealthRoundPortsV1)=>Promise<void>;wait?:(milliseconds:number)=>Promise<void>}>;

/** 🛡️ Holds incomplete direct edits of this checkout while the role runs; its failure never stops the health rounds.
 * @see ../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts */
export async function changeGuardV1(context:RemoteExecutionSidecarContextV1):Promise<void>{
 try{
  const [{runGuardV1},{typescriptFactsV1}]=await Promise.all([import("../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts"),import("../../../../../🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts")]);
  if(process.platform==="linux"){context.write("change guard: not available on Linux yet (recursive watching) / Änderungswächter: unter Linux noch nicht verfügbar (rekursives Beobachten)");return;}
  await runGuardV1(context.root,typescriptFactsV1,context.signal,notice=>context.write(`change guard: ${notice.line.en} / Änderungswächter: ${notice.line.de}`));
 }catch(error){context.write(`change guard stopped: ${(error as Error).message} / Änderungswächter beendet: ${(error as Error).message}`);}
}

/** 🏥️ Runs the compile health schedule of this machine as the `health` sidecar role until the signal aborts: it settles the fleet store, then runs rounds (`repo fleet schedule --watch`): every crate with its tests and every wasm crate per Cargo workspace once per tree revision, only while the machine is idle and at the lowest priority, shared over the idle machines, with the record published and one ticket per broken crate check. Without a fleet store it says so and asks again every ten minutes.
 * @see ../../../🏥️compile-health/🏃️round/🟦️.ts */
export async function runHealth(context:RemoteExecutionSidecarContextV1,ports:HealthSidecarPortsV1={}):Promise<void>{
 const environment={...context.environment} as NodeJS.ProcessEnv,languages=["en","de"] as const;
 const machine=ports.machine??(()=>healthMachineV1(context.root,environment,context.write,languages)),wait=ports.wait??(milliseconds=>sleep(milliseconds,context.signal));
 void (ports.guard??(ports.machine===undefined&&ports.watch===undefined?changeGuardV1:async()=>{}))(context);
 while(!context.signal.aborted){
  const found=await machine();
  if(found===undefined){context.write("compile health: this checkout has no fleet store yet, asking again in 10 min / Kompilier-Gesundheit: dieser Checkout hat noch keinen Flottenspeicher, neuer Versuch in 10 min");await wait(HEALTH_SIDECAR_RETRY_MILLISECONDS_V1);continue;}
  await (ports.watch??healthWatchV1)({root:context.root,origin:found.origin,store:found.store},healthRealPortsV1(context.root,found,environment,context.write,languages,context.signal));
 }
}
