import { fileURLToPath } from "node:url";
import {workspaceCallerV1} from "../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🧊️frozen-origin/🟦️.ts";
import { runPolicyExit } from "../🏃️runner/🟦️.ts";
import { createScriptProcessEnvelope, readScriptPolicy, receiveScriptProcessInvocation, runScriptMain, SCRIPT_PROCESS_INVOCATION_ENV, type ScriptInvocation, ScriptRouter, withReceivedImplementationPinV1, withScriptInvocationCapacityV1, withScriptProcessEnvelope } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import type { ScriptServiceCapacityV1 } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { retryOnConcurrentEditV1 } from "../../../../../../🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {runWithStaleReexecV1} from "../../🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs";

/** ♻️ Restarts a direct root command only after its invocation and capacity scope have retired. The command is one invocation of one process, so it commits to the implementation it loaded for its whole run (`withReceivedImplementationPinV1`, process wide): a peer edit of a loaded module, a moved format stamp or an edited preparation source is left to the next command and never aborts or replans a run that already did hours of work; only a failure to load a module (a half edit) or an explicit request restarts it, and the replacement resumes what the run registered (`registerRestartResumptionV1`).
 * @see ../../🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs */
export function runRootCommandWithRestartV1(run:()=>Promise<void>,options:Omit<NonNullable<Parameters<typeof runWithStaleReexecV1>[1]>,"outermost">={}){
  const environment=options.environment??process.env;
  return runWithStaleReexecV1(()=>withReceivedImplementationPinV1(run,true),{...options,environment,outermost:environment[SCRIPT_PROCESS_INVOCATION_ENV]===undefined});
}

/** 🚪️When argv contains `policy`, runs this bundle's policy lint and exits. */
export async function dispatchPolicyArgv(segments: string[], scriptUrl: string): Promise<boolean> {
  if (process.env.SEMIO_MCP_LIGHT_FRONT === "on" && segments[0] === "dev" && segments[1] === "mcp") await (await import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🪶️front/🔀️exchange/🟦️.ts")).replaceMcpLaunchWithFrontV1(segments, scriptUrl);
  if (segments[0] !== "policy") return false;
  setTimeout(async () => {
    try {
      await runPolicyExit(fileURLToPath(scriptUrl));
    } catch (e) {
      console.error(e);
      process.exit(1);
    }
  }, 0);
  return true;
}

/** ▶️Policy-only bundle entry when no other subcommands are registered. */
export async function runPolicyOnlyMain(scriptUrl: string): Promise<void> {
  const segments = process.argv.slice(2);
  if (await dispatchPolicyArgv(segments, scriptUrl)) return;
  console.error("usage: repo ./📜️script.ts policy");
  process.exit(1);
}

/** 📜️Workspace root `script.ts` entry (no policy dispatch). */
export async function runWorkspaceScriptMain(router: ScriptRouter, options:Readonly<{argv?:readonly string[];capacityEnvironment?:Readonly<Record<string,string>>;capacityPending?:Promise<Readonly<Record<string,string>>>|(()=>Promise<Readonly<Record<string,string>>>);serviceCapacity?:ScriptServiceCapacityV1;freshCapabilities?:()=>Promise<Readonly<Record<string,unknown>>>;retryFreshBuild?:boolean;withReceivedInvocation?:(invocation:ScriptInvocation,dispatch:(selected?:ScriptInvocation)=>Promise<void>)=>Promise<void>}>={}): Promise<void> {
  const argv = options.argv === undefined ? undefined : Object.freeze([...options.argv]);
  const withCapacity = (invocation: ScriptInvocation, run: () => Promise<void>) => withScriptInvocationCapacityV1(invocation, options.capacityEnvironment ?? {}, run, options.capacityPending, options.serviceCapacity);
  const run = (invocation: ScriptInvocation) => withCapacity(invocation, () => runScriptMain(router, { invocation, argv }));
  const scoped = (invocation:ScriptInvocation) => options.withReceivedInvocation ? options.withReceivedInvocation(invocation,(selected=invocation)=>run(selected)) : run(invocation);
  if (process.env[SCRIPT_PROCESS_INVOCATION_ENV] !== undefined) return receiveScriptProcessInvocation(process.env, invocation => withCapacity(invocation, () => scoped(invocation)));
  const policy = readScriptPolicy({ version: 1, owner: "workspace-root", maximumElapsedMilliseconds: 0 });
  const capabilities = await options.freshCapabilities?.() ?? workspaceCallerV1(router.repoRoot,process.env);
  const birth = (dispatch = scoped) => withScriptProcessEnvelope(createScriptProcessEnvelope(policy, capabilities, Date.now()), dispatch);
  if (!options.retryFreshBuild) return birth();
  let signal: AbortSignal | undefined;
  return retryOnConcurrentEditV1("build", () => {
    signal = undefined;
    return birth(original => {
      signal = original.control.signal;
      return scoped(original);
    });
  }, { retryable: () => signal?.aborted === false });
}
