import {unitCacheChainEnvironmentV1,unitCacheEnvironmentV1} from "../🚪️launch/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;

/** 🔗️ What the native `repo cargo` session tells the chain about one launch: the cache, its lane (id and directory), the scheduler it keeps as the inner program, the real compiler and its toolchain, the crates compiled for their own sake (`focus`, empty for a leaf pass: every unit may then be served from the cache), the slots and the checkout. */
export type NativeChainRequestV1=Readonly<{cacheRoot:string;lane:string;laneRoot:string;scheduler:string;compiler:string;toolchain:string;focus:readonly string[];slots:number;lightSlots?:number;workspaceRoot?:string}>;

/** 🔗️ The variables that route every compiler call of the native Cargo session through the unit cache with the wrapper that `wrapper` names: the one assembly of {@link unitCacheChainEnvironmentV1} (so the key, the lane and the fleet tier are those of the TS session), the scheduler as the inner program (it keeps the memory admission of every miss), build-script units and the native broker’s unsupported replay capability. Pure: the fleet tier reads `environment` only.
 * @see ../🚪️launch/🟦️.ts */
export function nativeSessionChainEnvironmentV1(wrapper:string,input:NativeChainRequestV1,environment:Environment):Record<string,string>{
 return unitCacheChainEnvironmentV1({wrapper,cacheRoot:input.cacheRoot,lane:input.lane,laneRoot:input.laneRoot,inner:[input.scheduler,input.compiler],toolchain:input.toolchain,focus:input.focus,slots:input.slots,...input.lightSlots?{lightSlots:input.lightSlots}:{},...input.workspaceRoot===undefined?{}:{workspaceRoot:input.workspaceRoot},environment,features:{buildScripts:true,brokerReplay:"unsupported"}});
}

/** 🔗️ The block the native session applies to Cargo's environment: it seals the stand-in wrapper into the cache root and assembles {@link nativeSessionChainEnvironmentV1}. `{SEMIO_UNIT_CACHE:"off",…}` (with the bilingual refusal) when no wrapper could be made: the session then keeps its scheduler wrapper and runs uncached, never half-working. `SEMIO_UNIT_CACHE=off` in the environment gives the same answer without sealing anything.
 * @see ../🚪️launch/🟦️.ts */
export function nativeSessionChainV1(input:NativeChainRequestV1,environment:Environment,wrap:typeof unitCacheEnvironmentV1=unitCacheEnvironmentV1):Record<string,string>{
 if(environment.SEMIO_UNIT_CACHE==="off")return{SEMIO_UNIT_CACHE:"off"};
 return wrap({cacheRoot:input.cacheRoot,lane:input.lane,laneRoot:input.laneRoot,scheduler:input.scheduler,compiler:input.compiler,toolchain:input.toolchain,focus:input.focus,slots:input.slots,...input.lightSlots?{lightSlots:input.lightSlots}:{},...input.workspaceRoot===undefined?{}:{workspaceRoot:input.workspaceRoot},environment,features:{buildScripts:true,brokerReplay:"unsupported"}});
}
