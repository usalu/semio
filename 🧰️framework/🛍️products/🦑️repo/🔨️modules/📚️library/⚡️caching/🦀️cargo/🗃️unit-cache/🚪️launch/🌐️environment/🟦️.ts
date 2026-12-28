import {existsSync} from "node:fs";
import {dirname,join} from "node:path";
import {UNIT_CACHE_POLICY_V1} from "../../🔏️key/🟦️.ts";

const replay=UNIT_CACHE_POLICY_V1.broker.replay;
export type UnitCacheChainFeaturesV1=Readonly<{buildScripts?:boolean;brokerReplay?:keyof typeof replay.modes}>;
import {fleetCacheRootV1,readLocalFleetCacheFactsV1,resolveRemoteCacheV1} from "../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";

/** 🛰️ The fleet cache as the rustc wrapper reads it (`SEMIO_REMOTE_CACHE_*`), resolved once per Cargo process by the one resolver of the remote cache (the environment first, field by field, then the fleet facts of this machine's local copy; the copy is read, never refreshed, so a launch waits for no network). Empty when the tier is switched off (`SEMIO_UNIT_CACHE_REMOTE=off`) or nothing names a cache. The token travels in the environment like the Nx cache token does: every process of the Cargo tree can read it. */
export function fleetRemoteEnvironmentV1(environment:Readonly<Record<string,string|undefined>>=process.env,workspaceRoot?:string):Record<string,string>{
 try{
  if(environment.SEMIO_UNIT_CACHE_REMOTE==="off")return{};
  const root=workspaceRoot??fleetCacheRootV1(environment),copy=root===undefined?undefined:readLocalFleetCacheFactsV1(root);
  const resolved=resolveRemoteCacheV1(environment,copy===undefined||root===undefined?{}:{root,copy});
  if(resolved===undefined)return{};
  const contract=resolved.contract;
  return{SEMIO_REMOTE_CACHE_ENDPOINT:contract.endpoint,SEMIO_REMOTE_CACHE_INSTANCE:contract.instance,SEMIO_REMOTE_CACHE_ACCESS:contract.access,SEMIO_REMOTE_CACHE_UPLOAD:String(contract.upload),SEMIO_REMOTE_CACHE_TIMEOUT_SECONDS:String(contract.timeoutSeconds),SEMIO_REMOTE_CACHE_RETRIES:String(contract.retries),...(resolved.token===undefined?{}:{SEMIO_REMOTE_CACHE_TOKEN:resolved.token}),...(resolved.generation===null?{}:{SEMIO_REMOTE_CACHE_GENERATION:String(resolved.generation)}),...(resolved.environment.SEMIO_REMOTE_CACHE_SIGNED==="1"&&root!==undefined?{SEMIO_REMOTE_CACHE_SIGNED:"1",SEMIO_UNIT_CACHE_WORKSPACE_ROOT:root}:{})};
 }catch{return{};}
}

/** 🏠️ The checkout that holds `start`: the nearest directory above it (or it) with the replica's `.cache/f/machine.json`; `undefined` outside any checkout. A launcher that was not started by `repo` (no `SEMIO_WORKSPACE_ROOT`) still names its checkout, so the fleet tier, the offload and their counters never silently switch off. */
export function checkoutRootFromV1(start:string):string|undefined{
 for(let at=start;;at=dirname(at)){if(existsSync(join(at,".cache","f","machine.json")))return at;if(dirname(at)===at)return undefined;}
}

/** 🧩️ The one assembly of the environment block that routes every compiler call of a Cargo process through the unit cache, whoever launches it (`repo cargo` through {@link unitCacheEnvironmentV1}, the native-build driver for its passes): the wrapper, the cache and lane, the compiler chain (`inner`), the slots and the fleet tier ({@link fleetRemoteEnvironmentV1}, empty when `SEMIO_UNIT_CACHE_REMOTE=off`). Nothing else builds these variables, so no entry point can leave the fleet out. */
export function unitCacheChainEnvironmentV1(input:Readonly<{wrapper:string;cacheRoot:string;lane:string;laneRoot:string;inner:readonly string[];toolchain?:string;focus:readonly string[];slots:number;lightSlots?:number;workspaceRoot?:string;environment?:Readonly<Record<string,string|undefined>>;features?:UnitCacheChainFeaturesV1}>):Record<string,string>{
 const environment=input.environment??process.env;
 const workspace=input.workspaceRoot??(environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment)||checkoutRootFromV1(input.cacheRoot)||checkoutRootFromV1(process.cwd()));
 return{
  RUSTC_WRAPPER:input.wrapper,
  SEMIO_UNIT_CACHE_ROOT:input.cacheRoot,
  ...((input.environment??process.env).SEMIO_UNIT_CACHE_REMOTE==="off"?{SEMIO_UNIT_CACHE_REMOTE:"off"}:{}),
  SEMIO_UNIT_CACHE_LANE:input.lane,
  SEMIO_UNIT_CACHE_LANE_ROOT:input.laneRoot,
  SEMIO_UNIT_CACHE_INNER:JSON.stringify(input.inner),
  ...(input.toolchain===undefined?{}:{SEMIO_UNIT_CACHE_TOOLCHAIN:input.toolchain}),
  SEMIO_UNIT_CACHE_SLOTS:String(input.slots),
  SEMIO_UNIT_CACHE_FOCUS:input.focus.join(","),
  ...(input.lightSlots?{SEMIO_UNIT_CACHE_LIGHT_SLOTS:String(input.lightSlots)}:{}),
  ...(input.features?.buildScripts?{SEMIO_UNIT_CACHE_BUILD_SCRIPTS:"on"}:{}),
  ...(input.features?.brokerReplay===undefined?{}:{[replay.environment]:replay.modes[input.features.brokerReplay]}),
  ...(workspace?{SEMIO_UNIT_CACHE_WORKSPACE_ROOT:workspace}:{}),
  ...fleetRemoteEnvironmentV1(input.environment,workspace),
 };
}

