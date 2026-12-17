/** 🔄️ The pre-admission lock refresh visits every selected workspace owner once, in order, through its lock port. */
import {test,expect} from "bun:test";
import {refreshCargoLocksV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

test("refreshCargoLocksV1 refreshes each selected owner once through the lock port",async()=>{
 const seen:string[]=[],control={signal:new AbortController().signal,publish:async()=>{},remainingMilliseconds:()=>null,yieldContinuation:async()=>{}} as never;
 const owners=fixture.owners.map(manifest=>({directory:manifest.split("/")[0]!,manifest,lock:manifest.replace("Toml","Lock"),contribution:{} as never,memberManifests:[manifest]}));
 const refreshed=await refreshCargoLocksV1("/unused",owners,{},control,{lock:async owner=>{seen.push(owner.manifest);}});
 expect(seen).toEqual(fixture.owners);
 expect(refreshed).toEqual(fixture.refreshed);
});
