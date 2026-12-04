import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {processPidLivenessV1} from "../../../🔖️identity/🫀️pid-existence/🟦️.ts";
import {buildLeaseReportV1,readLeaseQueuesV1} from "../../📋️status/🟦️.ts";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import vector from "./🧫️queue-liveness.json" with {type:"json"};

const resource="semio.compiler.host-capacity/v1",key=createHash("sha256").update(resource).digest("hex");
const entry=(pid:number)=>({version:1 as const,pid,startedAtMs:0,updatedAtMs:0,command:"c"+pid,directory:"/d",standing:{version:1 as const,priority:"agent" as const,implementation:{digest:"0123456789abcdef",loadedAtMs:0,components:{}},progressAtMs:0},holds:[{resource,mode:"shared" as const,sinceMs:1000,task:pid}],waits:[]});
const ticket=(pid:number,position:number,mode:"shared"|"exclusive")=>({hash:key,position,queued:5,arrivedAtMs:1000+position,pid,mode});

test("the host probe distinguishes a live process from a reaped child",async()=>{
 const child=Bun.spawn([process.execPath,"-e","setTimeout(() => {}, 60000)"]);
 try {
  expect(processPidLivenessV1(process.pid)).toBe("present");
  expect(processPidLivenessV1(child.pid)).toBe("present");
 }finally{
  child.kill();
  await child.exited;
 }
 expect(processPidLivenessV1(child.pid)).toBe("absent");
});

test("a holder's own arrival ticket behind an exclusive head is neither a wait nor a deadlock cycle",()=>{
 const report=buildLeaseReportV1({directory:"/d",atMs:5000,entries:[entry(1),entry(2),entry(3)],queues:[ticket(9,1,"exclusive"),ticket(1,2,"shared"),ticket(2,3,"shared"),ticket(3,4,"shared")],violations:[]});
 expect(report.waiters.filter(row=>[1,2,3].includes(row.pid))).toEqual([]);
 expect(report.cycles).toEqual([]);
 expect(report.holders.filter(row=>row.pid!==9).map(row=>row.pid).sort()).toEqual([1,2,3]);
});

test("a process that only queues shared behind an exclusive head still waits for it",()=>{
 const report=buildLeaseReportV1({directory:"/d",atMs:5000,entries:[entry(1)],queues:[ticket(9,1,"exclusive"),ticket(7,2,"shared"),ticket(1,3,"shared")],violations:[]});
 expect(report.waiters.map(row=>row.pid)).toEqual([7]);
 expect(report.waiters[0]!.blockers.length).toBeGreaterThan(0);
});

test("lease status recomputes the displayed queue after a process disappears",()=>{
 const directory=mkdtempSync(join(tmpdir(),"lease-status-"));
 const database=new Database(":memory:");
 try{
  const queue=join(directory,`${key}.queue`);
  mkdirSync(queue);
  const observations=new Map<number,number>();
  const probe=new Map<number,"present"|"absent"|"unknown">();
  database.exec("CREATE TABLE tickets(arrival INTEGER,pid INTEGER,mode TEXT,liveness TEXT)");
  const insert=database.prepare("INSERT INTO tickets VALUES(?1,?2,?3,?4)");
  for(const [index,row] of vector.tickets.entries()){
   const ordinal=index+1;
   writeFileSync(join(queue,`${ordinal.toString(36).padStart(10,"0")}-0000000-entry`),JSON.stringify({pid:row.pid,mode:row.mode}));
   probe.set(row.pid,row.liveness as "present"|"absent"|"unknown");
   insert.run(ordinal,row.pid,row.mode,row.liveness);
  }
  const queues=readLeaseQueuesV1(directory,pid=>{
   observations.set(pid,(observations.get(pid)??0)+1);
   return probe.get(pid)??"unknown";
  });
  const result=buildLeaseReportV1({directory,atMs:1000,entries:[],queues,violations:[]});
  const oracle=database.query<{pid:number;position:number;holder:number},[]>(
   `WITH active AS (
      SELECT pid,mode,row_number() OVER (ORDER BY arrival) AS position FROM tickets WHERE liveness <> 'absent'
    ), barrier AS (
      SELECT coalesce(min(CASE WHEN mode='exclusive' THEN position END),count(*)+1) AS position FROM active
    )
    SELECT active.pid,active.position,active.position < barrier.position OR active.position=1 AS holder
    FROM active CROSS JOIN barrier ORDER BY active.position`,
  ).all();
  expect(result.holders.map(row=>row.pid)).toEqual(vector.holds);
  expect(result.waiters.map(row=>({pid:row.pid,position:row.position}))).toEqual(vector.waits);
  expect(oracle.filter(row=>row.holder).map(row=>row.pid)).toEqual(vector.holds);
  expect(oracle.filter(row=>!row.holder).map(({pid,position})=>({pid,position}))).toEqual(vector.waits);
  expect(observations.get(41)).toBe(1);
  expect(result.waitFor.every(edge=>!edge.from.startsWith("41/")&&!edge.to.startsWith("41/"))).toBe(true);
 }finally{
  database.close();
  rmSync(directory,{recursive:true,force:true});
 }
});
