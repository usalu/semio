import {createNodeFilePortV1} from "../../../../../🕸️graph/🕰️generations/🟨️.mjs";
import {rootRewriterV1} from "../../../../../🕸️graph/🕰️generations/🌐️remote-exchange/🧳️portable/🟦️.ts";
import type {FleetExchangeV1} from "../../../../../🕸️graph/🕰️generations/🧾️owner-records/🛰️fleet-exchange/🟨️.mjs";
import {createSliceCodecV1,withFleetSliceV1} from "../../../../../🕸️graph/🕰️generations/🧾️owner-records/🛰️fleet-exchange/🗺️plan-slices/🟨️.mjs";
import {remoteOwnerExchangeV1} from "../../../../../🕸️graph/🕰️generations/🧾️owner-records/🛰️fleet-exchange/🔌️remote/🟦️.ts";

/** 🛰️ The plan graph of a slice worker through the fleet: a `current` request is answered by the graph a machine of the same tree published (`trees`: the fingerprints of this machine's generation store, read by the worker through the graph store it already opens), and otherwise `plan` loads it and the result is published in the background. `code` is the implementation of the service (equal on machines with the same code; it also stands for the registry identity, whose inputs are files the tree fingerprint covers). Without a remote cache endpoint (and without an injected `exchange`) there is no fleet and the caller plans alone. */
export function workerFleetSliceV1<S extends {readonly graph:unknown}>({root,environment,platform=`${process.platform}-${process.arch}`.toLowerCase(),code,trees,plan,exchange}:Readonly<{root:string;environment:Readonly<Record<string,string|undefined>>;platform?:string;code:string;trees:(options?:{signal?:AbortSignal})=>Promise<readonly string[]|undefined>;plan:(control:undefined,request:{arguments:readonly string[];tool?:string;graphPolicy?:string;signal?:AbortSignal})=>Promise<S>;exchange?:Pick<FleetExchangeV1,"fetchSlice"|"publishSlice"|"upload">}>){
 const fleet=exchange??remoteOwnerExchangeV1({environment,workspace:root,root,fs:createNodeFilePortV1(),platform});
 return fleet===undefined?undefined:withFleetSliceV1(plan,{exchange:fleet,identity:async()=>code,treesOf:trees,codec:createSliceCodecV1({neutralize:rootRewriterV1(root,"neutralize"),expand:rootRewriterV1(root,"expand")})});
}
