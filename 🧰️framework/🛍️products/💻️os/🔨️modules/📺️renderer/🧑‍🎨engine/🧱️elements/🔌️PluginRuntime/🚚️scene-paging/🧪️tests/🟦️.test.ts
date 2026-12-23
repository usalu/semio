import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json";
import {withMountedScenePagingV1} from "../🟦️.ts";
import {decodePackValue} from "@semio-tech/framework/packs";
import {uiRefreshSurfaceEvents} from "../../🖼️surface-refresh/🟦️.ts";

test("mounted action capability follows the actual supported window families",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout),page={bodyKey:"plan-body",nodeKey:"framework.resource.v1.owner",offset:1,rows:1},stale={bodyKey:"stale",nodeKey:"framework.resource.scene.v1",offset:0,rows:0};
 for(const row of fixture.cases){const view={windowInstances:row.mounted.map((windowKindId,index)=>({id:String(index),windowKindId})),treeWindows:[page,stale]},result=withMountedScenePagingV1(view,fixture.kinds),markers=result.treeWindows.filter(x=>x.nodeKey==="framework.resource.scene.v1").map(x=>x.bodyKey);expect(markers,row.id).toEqual(expected[row.id]);expect(markers).toEqual(row.expected);expect(result.treeWindows).toContainEqual(page);}
});

const plain=(value:unknown):unknown=>Array.isArray(value)?value.map(plain):value&&typeof value==="object"?"kind" in value&&(value as {kind:unknown}).kind==="uint"?Number((value as unknown as {value:bigint}).value):Object.fromEntries(Object.entries(value).map(([key,item])=>[key,plain(item)])):value;

test("every refreshed window reaches the guest as a scene page receiver and no panel does",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);
 const events=uiRefreshSurfaceEvents(7,fixture.refresh.request as never).map(event=>event.payload as {bodyKey:string;viewState:Uint8Array});
 expect(events.map(event=>event.bodyKey)).toEqual(fixture.refresh.surfaces.map(surface=>surface.bodyKey));
 expect(fixture.refresh.surfaces.map(surface=>[surface.bodyKey,surface.receives])).toEqual(JSON.parse(oracle.stdout).refresh);
 for(const[index,surface]of fixture.refresh.surfaces.entries())expect(plain(decodePackValue(events[index]!.viewState))).toEqual(surface.guestViewState);
});
