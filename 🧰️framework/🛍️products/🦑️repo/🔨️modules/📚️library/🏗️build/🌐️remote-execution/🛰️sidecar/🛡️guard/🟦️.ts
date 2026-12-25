import type {RemoteExecutionSidecarContextV1} from "../🧰️shared/🟦️.ts";

/** 🛡️ Holds incomplete direct edits of this checkout while the resident `agent` role runs (the `health` role rests between its rounds, so it cannot hold them); its failure never stops the role that hosts it.
 * @see ../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts */
export async function changeGuardV1(context:RemoteExecutionSidecarContextV1):Promise<void>{
 try{
  const [{runGuardV1},{typescriptFactsV1}]=await Promise.all([import("../../../../../🤝️shared-worktree/🧩️change-group/🛡️guard/🟦️.ts"),import("../../../../../🤝️shared-worktree/🧩️missing-half/🔌️adapters/🟦️.ts")]);
  if(process.platform==="linux"){context.write("change guard: not available on Linux yet (recursive watching) / Änderungswächter: unter Linux noch nicht verfügbar (rekursives Beobachten)");return;}
  await runGuardV1(context.root,typescriptFactsV1,context.signal,notice=>context.write(`change guard: ${notice.line.en} / Änderungswächter: ${notice.line.de}`));
 }catch(error){context.write(`change guard stopped: ${(error as Error).message} / Änderungswächter beendet: ${(error as Error).message}`);}
}
