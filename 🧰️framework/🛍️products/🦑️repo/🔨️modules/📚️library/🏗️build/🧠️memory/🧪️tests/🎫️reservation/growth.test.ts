import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,unlinkSync} from "node:fs";
import {join,resolve} from "node:path";
import {uptime} from "node:os";
import {holderStartV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {graphCurrentRecycleBudgetV1,graphParentManagedBytesV1} from "../../🟨️.mjs";
import cases from "./growth.json";
import {sliceFootprintRecycleDecisionV1} from "../../♻️recycle/🟨️.mjs";

test("recycle budget follows only its live paid reservation",()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("test artifacts required");const root=mkdtempSync(join(resolve(base),"grow-")),id="graph_growth_001",environment={SEMIO_GRAPH_MEMORY_MB:"8192",SEMIO_HOST_CAPACITY_DIRECTORY:root,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({version:1,id,jobs:1,cpu:1,memoryMegabytes:2651,fixedMegabytes:0,floorMegabytes:1981})};mkdirSync(join(root,"grants"));using db=new Database(":memory:");try{for(const row of cases){const grant={id:row.foreign?"foreign_0000001":id,operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:row.reserved,admittedAtMs:Date.now(),observedMegabytes:null,pid:row.dead?2147483647:process.pid,startMs:row.dead?1:holderStartV1(process.pid).startMs,bootAtMs:Math.round((Date.now()-uptime()*1000)/1000)*1000,...row.quiet?{quiet:true}:{}};const file=join(root,"grants",id+".json");if(row.missing){try{unlinkSync(file)}catch{}}else writeFileSync(file,JSON.stringify(grant));const cap=graphParentManagedBytesV1({SEMIO_GRAPH_MEMORY_MB:"8192"})/1048576,oracle=db.query("select case when ?1 or ?2 then ?3 else min(?4,max(1024,cast(?5*0.5 as integer))) end result").get(Number(Boolean(row.foreign||row.missing||row.dead)),Number(row.quiet??false),row.initial,cap,row.reserved) as {result:number};const budget=graphCurrentRecycleBudgetV1(environment,row.initial*1048576);expect(budget/1048576,row.name).toBe(oracle.result);const decision=sliceFootprintRecycleDecisionV1({environment:{SEMIO_SLICE_RECYCLE_HEAP_MB:"1000"},footprintBytes:3103*1048576,budgetBytes:budget,remaining:10});expect(Boolean(decision),row.name).toBe(3103>oracle.result)}}finally{rmSync(root,{recursive:true,force:true})}
});
