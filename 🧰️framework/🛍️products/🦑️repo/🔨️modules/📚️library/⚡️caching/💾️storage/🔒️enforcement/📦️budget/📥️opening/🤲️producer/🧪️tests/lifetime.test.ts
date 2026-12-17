import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {withLeaseTaskV1} from "@semio-tech/process/leases";
import {productProducerResourceV1,withProductProducerLifetimeV1,withProductRetirementExclusionV1} from "../🟦️.ts";
import {withPreparedPlaygroundProductsV1} from "../📸️playground.ts";
import fixture from "./lifetime.json" with {type:"json"};
test("product producer pins through work and excludes retirement",async()=>{expect(typeof withPreparedPlaygroundProductsV1).toBe("function");const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"producer-")),events:string[]=[],control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}},request={directory:root,resource:productProducerResourceV1("/products"),control};try{await withLeaseTaskV1(()=>withProductProducerLifetimeV1(request,async body=>{events.push("store-open");const value=await body();events.push("store-close");return value;},async()=>{events.push("producer");const held=await withLeaseTaskV1(()=>withProductRetirementExclusionV1(request,async()=>{}));expect(held.acquired).toBe(false);events.push("retirement-held");events.push("producer-done");}));const retired=await withLeaseTaskV1(()=>withProductRetirementExclusionV1(request,async()=>{events.push("retirement");}));expect(retired.acquired).toBe(true);const db=new Database(":memory:");try{expect((db.query("select json_extract(?1,'$[1]')='store-close' and json_extract(?1,'$[3]')='retirement-held' ok").get(JSON.stringify(events)) as {ok:number}).ok).toBe(1);expect(events).toEqual(fixture.events);}finally{db.close();}}finally{rmSync(root,{recursive:true,force:true});}});
