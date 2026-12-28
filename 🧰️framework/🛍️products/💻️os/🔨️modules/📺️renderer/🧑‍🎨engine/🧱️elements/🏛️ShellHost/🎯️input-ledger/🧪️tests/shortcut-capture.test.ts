import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./shortcut-cases.json" with {type:"json"};
import {captureShortcutDispatchV1,inputActionWindowV1} from "../🟦️.ts";
import {captureWindowMountV1,reconcileWindowMountsV1} from "../../⌨️window-scope/mount.ts";

test("shortcut captures issuing program and mount across asynchronous focus and remount",()=>{
 const db=new Database(":memory:");try{for(const row of fixture.cases){let mounts=reconcileWindowMountsV1(new Map(),new Set(["main","preview"]));const original=mounts.get("main")!,program={pluginId:"p",appId:"a",instanceId:1,spawnedId:null},capture=captureShortcutDispatchV1(input=>input,program,"main",mounts);
 if(row.remount)mounts=reconcileWindowMountsV1(mounts,new Set(["preview"]));mounts=reconcileWindowMountsV1(mounts,new Set(row.mounted));
 const action=capture({controllerId:"c",action:"run"});const current=captureWindowMountV1(()=>mounts,inputActionWindowV1(action,"preview"),action.shortcutWindow?.mount);
 const oracle=db.query("select ?1 and not ?2 live").get(Number(row.mounted.includes("main")),Number(row.remount===true)) as {live:number};expect(Boolean(oracle.live)).toBe(row.expected);expect(action.targetProgram).toEqual(program);expect(action.shortcutWindow).toEqual({id:"main",mount:original});expect(inputActionWindowV1(action,"preview")).toBe("main");expect(current()).toBe(row.expected);
 } const program={pluginId:"p",appId:"a",instanceId:1,spawnedId:null},explicit={pluginId:"q",appId:"b",instanceId:2,spawnedId:null};
 const action=captureShortcutDispatchV1(input=>input,program,null,new Map())({controllerId:"c",action:"run",targetProgram:explicit});
 expect(action.targetProgram).toBe(explicit);expect(action.shortcutWindow).toEqual({id:null,mount:null});expect(inputActionWindowV1(action,"later-focus")).toBeNull();
 }finally{db.close();}
});
