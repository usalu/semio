/** 🚪️ Law: no asynchronous touch of the group store starts before the store gate let it through, so a store whose opens are held leaves the fleet tiers as a plain miss and never an await that does not end. */
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {createStoreGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {fleetBlobOpenV1,fleetFetchContextV1,fleetFetchSettleV1,type FleetFetchContextV1} from "../../🟦️.ts";
import {fleetInstallManifestV1} from "../../📦️install/🟦️.ts";
import {fleetSetupOutputV1} from "../../🧰️setup/🟦️.ts";

const fetchContextOf=(storeRoot:string):FleetFetchContextV1=>fleetFetchContextV1({},undefined,{storeRoot,remote:undefined});

for(const row of fixture.cases)test(`a store that ends its probe as ${row.access} ${row.storeKept?"stays":"leaves"} the context`,async()=>{
 const gate=createStoreGateV1({probe:async()=>row.access as "ok"}),lines:string[]=[],store=`/semio-test-store/${row.access}`;
 const context={...fetchContextOf(store),say:(line:string)=>{lines.push(line);}};
 const first=await fleetFetchSettleV1(context,gate),second=await fleetFetchSettleV1(context,gate);
 expect(first.storeRoot).toBe(row.storeKept?store:undefined);expect(second.storeRoot).toBe(first.storeRoot);
 expect(lines.length).toBe(row.notices);
});

test("a store that does not answer ends the settle at once and without a store",async()=>{
 const gate=createStoreGateV1({probe:async()=>"waiting-for-consent"}),started=Date.now();
 expect((await fleetFetchSettleV1({...fetchContextOf("/semio-test-store/held"),say:()=>{}},gate)).storeRoot).toBeUndefined();
 expect(Date.now()-started).toBeLessThan(1000);
});

test("every fleet tier of a missing store answers as a miss and the setup builds locally without creating the store",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"fleet-gate-")),store=join(directory,"absent"),lines:string[]=[];
 try{
  const context={...fleetFetchContextV1({SEMIO_FLEET_FETCH:"on"},directory,{storeRoot:store,remote:undefined}),say:(line:string)=>{lines.push(line);}};
  expect(await fleetBlobOpenV1(context,"a".repeat(64))).toBeUndefined();
  expect(await fleetInstallManifestV1(context,"k".repeat(16))).toBeUndefined();
  let builds=0;
  const outcome=await fleetSetupOutputV1(context,{task:"gate-law",inputs:{a:"1"},kind:"host",base:join(directory,"base"),roots:["bin/tool"]},async()=>{builds++;},{say:()=>{}});
  expect(builds).toBe(1);expect(outcome.source).toBe("local");expect(outcome.published).toBe(false);
  expect(existsSync(store)).toBe(false);expect(lines.length).toBe(2);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
