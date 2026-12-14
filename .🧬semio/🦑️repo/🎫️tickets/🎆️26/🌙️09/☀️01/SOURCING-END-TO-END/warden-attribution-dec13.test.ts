import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./warden-attribution-schema-dec13.json" with {type:"json"};
import fixture from "./warden-attribution-dec13.json" with {type:"json"};
import {grantedWardenSubjectsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

const row=(pid:number,parent:number,mb:number)=>({pid,parent,group:pid,memoryKilobytes:mb*1024,stopped:false,elapsedSeconds:600,start:`S${pid}`,command:`worker-${pid}`});
const rows=fixture.rows.map(item=>row(item.pid,item.parent,item.megabytes));
const subject={id:"p10",pid:10,parent:1,kind:"script",capMegabytes:4096,rank:10,elapsedSeconds:600,megabytes:4683,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,start:"S10",owner:"script",scope:"tree" as const,signal:"SIGTERM" as const};
const grant={id:"g20",pid:20,startMs:400000,reservedMegabytes:4096};
test("only birth-verified booked subtrees are split from a capped parent",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const result=grantedWardenSubjectsV1(rows,[subject],[grant],1000000);
 expect(result.find(s=>s.pid===10)?.megabytes).toBe(fixture.expectedParent);
 expect(result.find(s=>s.pid===20)?.megabytes).toBe(fixture.expectedChild);
 for(const invalid of [{...grant,startMs:1},{...grant,startMs:undefined}]) expect(grantedWardenSubjectsV1(rows,[subject],[invalid],1000000).find(s=>s.pid===10)?.megabytes).toBe(4683);
 expect(grantedWardenSubjectsV1(rows,[subject],[],1000000).find(s=>s.pid===10)?.megabytes).toBe(4683);
});

test("already classified descendants are not subtracted twice",()=>{
 const child={...subject,id:"p20",pid:20,parent:10,megabytes:3683,start:"S20"};
 const result=grantedWardenSubjectsV1(rows,[{...subject,megabytes:1000},child],[grant],1000000);
 expect(result.find(s=>s.pid===10)?.megabytes).toBe(1000);
 expect(result.find(s=>s.pid===20)?.megabytes).toBe(3683);
 expect(result.find(s=>s.pid===20)?.grantMegabytes).toBe(4096);
});

test("an uncapped parent is left alone",()=>{
 const plain={...subject,capMegabytes:undefined};
 expect(grantedWardenSubjectsV1(rows,[plain],[grant],1000000).find(s=>s.pid===10)?.megabytes).toBe(4683);
});
