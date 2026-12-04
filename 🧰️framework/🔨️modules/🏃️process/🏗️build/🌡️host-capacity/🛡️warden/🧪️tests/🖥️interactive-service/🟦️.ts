import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json";
import {HOST_WARDEN_POLICY_V1,decideHostWardenV1,protectInteractiveWardenSubjectsV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";

const rows=fixture.rows.map(row=>({...row,stopped:false})) as HostWardenRowV1[];
const subject=(pid:number,scope:"tree"|"process",megabytes:number):HostWardenSubjectV1=>({id:String(pid),pid,kind:"test",rank:1,elapsedSeconds:100,megabytes,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,scope});
const subjects=[subject(10,"tree",10),subject(12,"process",300),subject(20,"tree",800)];
const grant={id:"service1",pid:11,reservedMegabytes:768,startMs:900000,interactiveService:true,serviceMegabytes:768};
const marked=(r=rows,g=grant)=>protectInteractiveWardenSubjectsV1(r,subjects,[g],fixture.nowMs);
const host={totalMegabytes:16000,availableMegabytes:1400,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure:"warn" as const,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null};

test("verified in-budget service protects every intersecting signal scope and sheds batch",()=>{
 const db=new Database(":memory:");try{db.exec("CREATE TABLE p(pid INTEGER,parent INTEGER,k INTEGER)");const put=db.query("INSERT INTO p VALUES (?,?,?)");for(const r of rows)put.run(r.pid,r.parent,r.memoryKilobytes);const result=db.query("WITH RECURSIVE tree(pid,k) AS (SELECT pid,k FROM p WHERE pid=11 UNION ALL SELECT p.pid,p.k FROM p JOIN tree ON p.parent=tree.pid) SELECT SUM(k)/1024 AS mb FROM tree").get() as {mb:number};expect(result.mb).toBe(fixture.expectedMegabytes);}finally{db.close();}
 const found=marked();expect(found.map(s=>s.interactiveService??false)).toEqual([true,true,false]);
 const decision=decideHostWardenV1(HOST_WARDEN_POLICY_V1,host,found,{level:"calm",calmTicks:0});expect(decision.level).toBe("guard");expect(decision.actions.some(a=>a.action==="suspend"&&a.id==="20")).toBe(true);expect(decision.actions.some(a=>a.action==="suspend"&&(a.id==="10"||a.id==="12"))).toBe(false);
});

test("missing identity, stale identity and over-budget tree receive no protection",()=>{
 expect(marked(rows,{...grant,startMs:0}).every(s=>!s.interactiveService)).toBe(true);
 expect(marked(rows,{...grant,interactiveService:false}).every(s=>!s.interactiveService)).toBe(true);
 expect(marked(rows,{...grant,serviceMegabytes:399}).every(s=>!s.interactiveService)).toBe(true);
 const over=marked(rows,{...grant,serviceMegabytes:399});
 expect(decideHostWardenV1({...HOST_WARDEN_POLICY_V1,keepRunning:0},host,over,{level:"calm",calmTicks:0}).actions.some(a=>a.action==="suspend"&&a.id==="12")).toBe(true);
});

test("critical danger and ceilings retain their existing decisions",()=>{
 const found=marked(),danger={...host,pressure:"critical" as const,availableMegabytes:100};
 const plain=found.map(({interactiveService,...s})=>s);
 expect(decideHostWardenV1(HOST_WARDEN_POLICY_V1,danger,found,{level:"guard",calmTicks:0}).actions).toEqual(decideHostWardenV1(HOST_WARDEN_POLICY_V1,danger,plain,{level:"guard",calmTicks:0}).actions);
 const capped=found.map(s=>s.pid===12?{...s,ceiling:{unit:"x",kind:"library" as const,megabytes:100,listed:false}}:s);
 expect(decideHostWardenV1(HOST_WARDEN_POLICY_V1,danger,capped,{level:"guard",calmTicks:0}).actions.some(a=>a.id==="12"&&a.reason==="ceiling")).toBe(true);
});
