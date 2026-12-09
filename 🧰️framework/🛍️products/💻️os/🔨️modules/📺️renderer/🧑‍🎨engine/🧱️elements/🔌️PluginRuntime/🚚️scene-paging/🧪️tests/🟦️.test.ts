import {test,expect} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json";
import {withMountedScenePagingV1} from "../🟦️.ts";

test("mounted action capability follows the actual supported window families",()=>{
 const oracle=spawnSync("python3",[fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(oracle.status,oracle.stderr).toBe(0);const expected=JSON.parse(oracle.stdout),page={bodyKey:"plan-body",nodeKey:"framework.resource.v1.owner",offset:1,rows:1},stale={bodyKey:"stale",nodeKey:"framework.resource.scene.v1",offset:0,rows:0};
 for(const row of fixture.cases){const view={windowInstances:row.mounted.map((windowKindId,index)=>({id:String(index),windowKindId})),treeWindows:[page,stale]},result=withMountedScenePagingV1(view,fixture.kinds),markers=result.treeWindows.filter(x=>x.nodeKey==="framework.resource.scene.v1").map(x=>x.bodyKey);expect(markers,row.id).toEqual(expected[row.id]);expect(markers).toEqual(row.expected);expect(result.treeWindows).toContainEqual(page);}
});
