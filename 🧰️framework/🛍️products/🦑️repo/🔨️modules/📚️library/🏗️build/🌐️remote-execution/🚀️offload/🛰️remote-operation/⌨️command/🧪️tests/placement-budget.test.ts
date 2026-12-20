import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runFleetRunCliV1} from "../🟦️.ts";
import {snapshotPreparationMegabytesV1} from "../../../../../📸️snapshot/🪶️preparation/🟦️.ts";
import {remoteMeasuredRecordV1} from "../../📏️measured/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {CHECKOUT_TEST_POLICY_V1} from "../../../🔬️checkout-test/📐️policy/🟦️.ts";
import {checkoutTestMemoRootV1} from "../../../🔬️checkout-test/🔌️client/🟦️.ts";
import {OFFLOAD_POLICY_V1} from "../../../📐️policy/🟦️.ts";
import fixture from "./placement-budget.json" with {type:"json"};

test("fleet run uses one effective memory budget through automatic placement",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"fleet-memory-")),db=new Database(":memory:");
 const oracle=db.query(`WITH budget AS (SELECT min(max(coalesce(?1,?2,3072),?3),?4) AS workerBudget),
  placement AS (SELECT workerBudget,max(workerBudget,coalesce(?5,0)) AS placement FROM budget)
  SELECT workerBudget,placement,min(?6,max(0,?7-?8))>=placement AS ships FROM placement`);
 try{
  for(const [index,row] of fixture.entries()){
   const file=`p${index}.test.ts`,arguments_={paths:[file]},rules=CHECKOUT_TEST_POLICY_V1.measured;
   writeFileSync(join(root,file),"");
   if(row.learnedPeak!==null)expect(remoteMeasuredRecordV1({root,memoRoot:checkoutTestMemoRootV1(root),id:"test-file",arguments:arguments_,exitCode:0,peakMegabytes:row.learnedPeak})).toBe(true);
   const learned=row.learnedPeak===null?null:Math.ceil(row.learnedPeak*rules.marginBasisPoints/10000);
   const expected=oracle.get(row.requestedMemory,learned,Math.max(rules.minimumMegabytes,snapshotPreparationMegabytesV1),schema.policy.budget.maximumMemoryMegabytes,row.requestedHeadroom,row.ledgerFree,row.available,schema.policy.headroom.reserveMegabytes);
   expect(expected,row.name).toEqual({workerBudget:row.workerBudget,placement:row.placement,ships:Number(row.ships)});
   const requests:unknown[]=[],peaks:(string|undefined)[]=[],lines:string[]=[];
   const args=["run","--on=any",...row.requestedMemory===null?[]:[`--memory=${row.requestedMemory}`],...row.requestedHeadroom===null?[]:[`--headroom=${row.requestedHeadroom}`],"test-file","--json",file];
   const status=await runFleetRunCliV1(root,args,{SEMIO_LANGUAGE:"en",SEMIO_FLEET_RUN_WIRE:"1",SEMIO_FLEET_RUN_FALLBACK:"off"},line=>lines.push(line),{scratch:root,registry:join(root,"registry"),progress:()=>{},ports:{
    replica:{origin:"requester",cut:async()=>({requester:{segment:1,bytes:1}}),ready:async()=>({ready:true,detail:"ready"}),digest:()=>"cut"},
    candidates:async()=>[{origin:"eligible"},{origin:"occupied",headroomMegabytes:0}],
    load:async()=>({expireSeconds:30,machines:[{origin:"eligible",headroom:true,ageSeconds:0,worker:{state:"idle"},freeMegabytes:row.ledgerFree,availableMegabytes:row.available}]}),
    openSession:async()=>({endpoint:"http://fixture.invalid",content:{} as never,instance:"main",token:undefined,executionToken:undefined,workspace:undefined}),
    ship:async({spec,platform})=>{
     const requestFile=spec.files.values().next().value;
     if(!requestFile)throw Error("Missing staged operation request");
     requests.push(JSON.parse(readFileSync(requestFile,"utf8")));
     peaks.push(platform.find(property=>property.name===OFFLOAD_POLICY_V1.property.peak)?.value);
     return {declined:"infrastructure",detail:"fixture"} as const;
    },
   }});
   expect(status,row.name).toBe(2);
   if(row.ships){
    expect(requests,row.name).toHaveLength(1);
    expect(requests[0],row.name).toMatchObject({target:{kind:"any",headroomMegabytes:row.placement}});
    expect(peaks,row.name).toEqual([String(row.workerBudget)]);
   }else{
    expect(requests,row.name).toHaveLength(0);
    expect(lines[0],row.name).toContain(`needs ${row.placement} MB`);
   }
  }
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
