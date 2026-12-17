import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {pendingWindowUiNode} from "@semio-tech/framework";
import {createBuiltNodeStoreCacheV1,publishWindowBodiesV1,windowStoreKeyV1,windowUiBodiesV1} from "./🟦️.ts";
import {uiNodeDomId} from "../../🗣️Interpreter/🪪️stable-dom-ids/🟦️.ts";
import fixture from "./window-heads.json" with {type:"json"};

test("window refresh publishes stable observable heads",()=>{
 const cache=createBuiltNodeStoreCacheV1(),db=new Database(":memory:"),node=(value:string,activity="idle")=>({...pendingWindowUiNode(),activity,component:{type:"text",value,emphasize:null}} as any);
 try{const first=node(fixture.initial),pending=windowUiBodiesV1({},publishWindowBodiesV1(cache,"session",[["w",undefined]]));expect(pending.w?.store).toBeDefined();expect(pending.w!.store.getState().surface).toBe("window:w");const heads=windowUiBodiesV1(pending,publishWindowBodiesV1(cache,"session",[["w",first]]));expect(heads.w?.store).toBe(pending.w?.store);expect(cache.nodeOf(heads.w!.store)?.component).toMatchObject({value:fixture.initial});
 let changes=0;const off=heads.w!.store.subscribeRevision(()=>changes++);const kept=windowUiBodiesV1(heads,publishWindowBodiesV1(cache,"session",[["w",undefined]]));expect(kept).toBe(heads);const next=windowUiBodiesV1(kept,publishWindowBodiesV1(cache,"session",[["w",node(fixture.updated,fixture.activity)]]));expect(next.w?.store).toBe(heads.w?.store);expect(next.w?.activity).toBe(fixture.activity);expect(cache.nodeOf(next.w!.store)?.component).toMatchObject({value:fixture.updated});expect(changes).toBe((db.query("select 1 n").get() as {n:number}).n);cache.forceReload(windowStoreKeyV1("session","w"),node(fixture.updated,fixture.activity));cache.flushPendingReloads();expect(changes).toBe(2);expect(next.w!.store.getState().surface).toBe("window:w");expect(uiNodeDomId(next.w!.store.getState().surface,"sourcing-filter-module-slabs",1)).toBe("window:w/sourcing-filter-module-slabs");const switched=windowUiBodiesV1(next,publishWindowBodiesV1(cache,"other-session",[["w",undefined]]));expect(switched.w?.store).not.toBe(next.w?.store);expect(switched.w!.store.getState().surface).toBe("window:w");expect(()=>cache.storeFor(windowStoreKeyV1("session","w"),first,"window:other")).toThrow("surface changed");off();
 }finally{db.close();}
});
