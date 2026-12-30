import { randomBytes } from "node:crypto";
import { isAbsolute, join } from "node:path";
import { preparePersistentPhysicalLockV1 } from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import { currentAgentSessionV1 } from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🌿️current/🟦️.ts";
import { agentSessionAddressV1 } from "../../../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🗄️store/🟦️.ts";
import { hostCapacityDirectoryV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import { hostWardenDirectoryV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts";
import { readGrants, readWaiters } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import { readHostWardenStateV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import { BUILD_HOST_CAPACITY_POLICY_V1 } from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import capacitySchema from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with { type: "json" };
import { runPhysicalCapacityCommandV1 } from "../../🌡️host-capacity/⌨️command/🏃️run/🟦️.ts";
import { readDiskWatermarkStateV1 } from "../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts";
import policy from "../🔣️.json" with { type: "json" };
import{backgroundPromotionEnvironmentV1,backgroundRefreshCommandV1}from"./🌡️background/🟦️.ts";
import{sizedPublicationV1}from"../🔁️promoter/🎟️capacity/🟦️.ts";

const capacityProtocol = capacitySchema.definitions.Protocol.const;
type RefreshPortsV1 = Readonly<{
  disk?: typeof readDiskWatermarkStateV1;
  idle?: () => boolean;
  run?: typeof runPhysicalCapacityCommandV1;
}>;

/** 🛑️ Defers optional capture while the guard is unavailable or holding, or managed work is running or queued. */
export function backgroundRefreshEligibleV1(input:Readonly<{warden:"clear"|"hold"|"unknown";grants:readonly Readonly<{operation:string;reservedMegabytes:number;observedMegabytes:number|null}>[];waiters:number}>):boolean{
 return input.warden==="clear"&&input.waiters===0&&input.grants.every(row=>row.operation==="interactive-service"&&row.reservedMegabytes<=policy.light.idleResidentMaximumMegabytes&&row.observedMegabytes!==null&&row.observedMegabytes<=row.reservedMegabytes);
}

/** 🔎️ Observes the machine-wide admission ledger without reclaiming its records. */
export function backgroundRefreshIdleV1(environment:NodeJS.ProcessEnv):boolean{
 try{
  if(environment[capacityProtocol.switchEnvironment]==="off"||!environment.SEMIO_TOOL_REPO||!isAbsolute(environment.SEMIO_TOOL_REPO))return false;
  const directory=hostCapacityDirectoryV1(environment),now=Date.now(),state=readHostWardenStateV1(directory,now);
  return backgroundRefreshEligibleV1({warden:state===null||state.atMs>now?"unknown":state.hold||state.level!=="calm"?"hold":"clear",grants:readGrants(directory,now,BUILD_HOST_CAPACITY_POLICY_V1,undefined,undefined,false),waiters:readWaiters(directory,now,BUILD_HOST_CAPACITY_POLICY_V1,undefined,false).length});
 }catch{return false;}
}

/** 🔒️ Serializes the check, claim and publication of one optional refresh without waiting. */
export function withBackgroundRefreshClaimV1<T>(directory:string,run:()=>T):T|undefined{
 const lock=preparePersistentPhysicalLockV1(join(directory,"background.guard"));
 try{if(!lock.tryLock("exclusive"))return undefined;return run();}finally{lock.close();}
}

/** 🔐️ Rechecks host idleness under the machine-wide refresh claim. */
export function withIdleBackgroundRefreshClaimV1<T>(environment:NodeJS.ProcessEnv,run:()=>T):T|undefined{
 return withBackgroundRefreshClaimV1(hostCapacityDirectoryV1(environment),()=>backgroundRefreshIdleV1(environment)?run():undefined);
}

export{backgroundRefreshCommandV1};

/** 🎫️ Starts the detached refresh only inside an independently held native capacity reservation. */
export async function refreshWithCapacityV1(
  script: string, argv: readonly string[], language: "en" | "de", environment: NodeJS.ProcessEnv,
  signal: AbortSignal, ports: RefreshPortsV1 = {},
): Promise<number> {
  const executable = environment.SEMIO_TOOL_REPO;
  if (signal.aborted || !backgroundRefreshCommandV1(argv) || !executable || !isAbsolute(executable) || environment[capacityProtocol.switchEnvironment] === "off" || !(ports.idle ?? (()=>backgroundRefreshIdleV1(environment)))()) return 75;
  const directory = hostCapacityDirectoryV1(environment);
  const disk = (ports.disk ?? readDiskWatermarkStateV1)(hostWardenDirectoryV1(directory));
  if (disk?.enabled && disk.mode === "enforce" && disk.level === "hard") return 75;
  const session = currentAgentSessionV1({ environment });
  const admitted = { ...backgroundPromotionEnvironmentV1(environment), [policy.modeVariable]: "promote" };
  const wait = new AbortController();
  const deadline = setTimeout(() => wait.abort(), policy.light.refreshDebounceMilliseconds);
  try {
    return await (ports.run ?? runPhysicalCapacityCommandV1)(directory, {
      id: randomBytes(16).toString("base64url"), address: agentSessionAddressV1(session), weight: session.budget.weight, language,
    }, [`--memory=${Math.min(policy.promotion.verify.stageMegabytes,sizedPublicationV1(directory,environment,policy.promotion.verify.publicationMegabytes).megabytes)}`, `--class=${policy.light.refreshClass}`, "--elastic"],
    [process.execPath, script, ...argv], admitted, undefined, AbortSignal.any([signal, wait.signal]), () => clearTimeout(deadline));
  } finally {
    clearTimeout(deadline);
  }
}

if (import.meta.main) {
  const [language, script, ...argv] = process.argv.slice(2);
  const stop = new AbortController(), cancel = () => stop.abort();
  process.once("SIGINT", cancel);
  process.once("SIGTERM", cancel);
  try {
    process.exitCode = script && (language === "en" || language === "de")
      ? await refreshWithCapacityV1(script, argv, language, process.env, stop.signal) : 75;
  } catch {
    process.exitCode = 75;
  } finally {
    process.off("SIGINT", cancel);
    process.off("SIGTERM", cancel);
  }
}
