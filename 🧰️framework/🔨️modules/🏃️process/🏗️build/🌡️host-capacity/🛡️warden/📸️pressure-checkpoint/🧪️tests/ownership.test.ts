import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,readFileSync,readdirSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runHostWardenLoopV1} from "../../🔁️loop/🟦️.ts";
import {TEST_WARDEN_INPUT_V1} from "../../🧪️tests/🎛️policy/🟦️.ts";
import Ajv from "ajv";
import {pressureCheckpointV2} from "../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./ownership.json" with {type:"json"};
import pressure from "./🔣️.json" with {type:"json"};
import windows from "./windows-ownership.json" with {type:"json"};

const policy=schema.definitions.PressureCheckpointPolicy.const;
const validate=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});
const at=fixture.atMs;
const stamp=(seconds:number)=>{
 const d=new Date(at-seconds*1000),time=[d.getHours(),d.getMinutes(),d.getSeconds()].map(x=>String(x).padStart(2,"0")).join(":");
 return ["Sun","Mon","Tue","Wed","Thu","Fri","Sat"][d.getDay()]+" "+["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"][d.getMonth()]+" "+d.getDate()+" "+time+" "+d.getFullYear();
};
type Input=Parameters<typeof pressureCheckpointV2>[0];
const input:Input={
 atMs:at,startedAtMs:at-50,host:pressure.input.host as Input["host"],decision:pressure.input.decision as Input["decision"],
 rows:fixture.processes.map(row=>({pid:row.pid,parent:row.parent,elapsedSeconds:row.seconds,start:"startKnown" in row&&row.startKnown===false?"":stamp(row.seconds)})),
 grants:fixture.grants.map(row=>({...row,...typeof row.seconds==="number"?{startMs:at-row.seconds*1000}:{}})),
 subjects:fixture.subjects.map(row=>({
  id:String(row.pid),pid:row.pid,kind:"cargo",rank:0,scope:"tree",elapsedSeconds:row.seconds??0,megabytes:100,
  start:row.seconds===null?"":stamp(row.seconds),suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false,
 })),
};

test("Windows census birth compares exact epoch milliseconds and rejects an ambiguous snapshot creator",()=>{
 const zero={...input.subjects[0]!,start:"",elapsedSeconds:0};
 const record=pressureCheckpointV2({...input,atMs:windows.atMs,startedAtMs:windows.atMs-50,
  rows:windows.rows.map(row=>({...row,elapsedSeconds:0,start:""})),
  grants:windows.grants.map(row=>({...row,reservedMegabytes:100})),
  subjects:windows.subjects.map(({pid})=>({...zero,pid})),
 },"windows-census");
 expect(validate(record),JSON.stringify(validate.errors)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("create table process(pid integer, parent integer, birth integer); create table booking(pid integer, id text, birth integer)");
  for(const row of windows.rows)db.query("insert into process values (?,?,?)").run(row.pid,row.parent,row.birthEpochMs??null);
  for(const row of windows.grants)db.query("insert into booking values (?,?,?)").run(row.pid,row.id,row.startMs);
  const ancestors=db.query(`with recursive tree(pid,parent,birth,depth) as (
    select pid,parent,birth,0 from process where pid=$pid and birth<=$at
    union all
    select p.pid,p.parent,p.birth,t.depth+1 from process p join tree t on p.pid=t.parent and p.birth<t.birth
   )
   select booking.id from tree join booking on booking.pid=tree.pid and booking.birth=tree.birth order by tree.depth`);
  for(const row of windows.subjects){
   const subject=record.subjects.find(subject=>subject.pid===row.pid)!;
   expect(ancestors.all({$pid:row.pid,$at:windows.atMs}),row.pid.toString()).toEqual(row.grants.map(id=>({id})));
   expect(subject.ownership.links.map(link=>record.grants[link.grant]!.id),row.pid.toString()).toEqual(row.grants);
   expect(subject.ownership.unverified,row.pid.toString()).toBe(row.unverified);
  }
  const direct=record.subjects.find(subject=>subject.pid===10);
  const directGrant=record.grants.find(grant=>grant.id==="same-parent");
  expect(direct?.start).toBe("2022-06-18T04:26:40.000Z");
  expect(directGrant?.observedStart).toBe(direct?.start);
 }finally{db.close();}
});

test("checkpoint links only the same sampled birth and bounded process ancestry",()=>{
 const record=pressureCheckpointV2(input,"fixture");
 expect(record.version).toBe(2);
 expect(validate(record),JSON.stringify(validate.errors)).toBe(true);
 expect(record.grants.find(grant=>grant.id==="inner")?.parentId).toBe("outer");
 using database=new Database(":memory:");
 const oracle=database.query<{pid:number;id:string;depth:number},[string,string,string]>(`
  WITH RECURSIVE census AS (SELECT value AS p FROM json_each(?1)),
  unique_births AS (
   SELECT p ->> '$.pid' AS pid, p ->> '$.parent' AS parent, p ->> '$.seconds' AS seconds
   FROM census GROUP BY pid HAVING count(*)=1 AND coalesce(p ->> '$.startKnown',1)=1
  ),
  subjects AS (SELECT value AS s FROM json_each(?2)),
  ancestry(subject,pid,parent,seconds,depth,seen) AS (
   SELECT pid,pid,parent,seconds,0,printf(',%d,',pid)
   FROM unique_births JOIN subjects ON s ->> '$.pid'=pid AND s ->> '$.seconds'=seconds
   UNION ALL
   SELECT subject,b.pid,b.parent,b.seconds,depth+1,seen||b.pid||','
   FROM ancestry a JOIN unique_births b ON a.parent=b.pid AND b.seconds>=a.seconds
   WHERE a.parent>1 AND depth<32 AND instr(seen,printf(',%d,',b.pid))=0
  ),
  grants AS (SELECT value AS g FROM json_each(?3))
  SELECT subject AS pid, g ->> '$.id' AS id, depth
  FROM ancestry JOIN grants ON g ->> '$.pid'=ancestry.pid AND g ->> '$.seconds'=ancestry.seconds
  ORDER BY subject, depth, id`);
 const expected=oracle.all(JSON.stringify(fixture.processes),JSON.stringify(fixture.subjects),JSON.stringify(fixture.grants));
 const actual=record.subjects.flatMap(subject=>subject.ownership.links.map(link=>({pid:subject.pid,id:record.grants[link.grant]!.id,depth:link.depth}))).sort((a,b)=>a.pid-b.pid||a.depth-b.depth);
 expect(actual).toEqual(expected);
 for(const row of fixture.subjects)expect(record.subjects.find(subject=>subject.pid===row.pid)?.ownership.unverified,row.pid.toString()).toBe(row.unverified);
 expect(Object.hasOwn(record,"bootAtMs")).toBe(false);
});

test("checkpoint budget keeps deterministic prefixes and counts associations it cannot retain",()=>{
 const b=fixture.bounded,extraGrant=(id:string,pid:number,memory:number)=>({id,pid,reservedMegabytes:memory,startMs:at-b.seconds*1000,parentId:"parent-"+ "x".repeat(50)});
 const own=Array.from({length:b.grantCount},(_,i)=>extraGrant("same-"+i,b.pid,1000-i));
 const many=Array.from({length:b.otherGrants},(_,i)=>extraGrant("other-"+i+"x".repeat(50),100+i,2000-i));
 const rows=[{pid:b.pid,parent:1,elapsedSeconds:b.seconds,start:stamp(b.seconds)}];
 const subject={...input.subjects[0]!,pid:b.pid,start:stamp(b.seconds),megabytes:9000};
 const checkpoint=(grants:Input["grants"],subjects:Input["subjects"])=>pressureCheckpointV2({...input,rows,grants,subjects},"p".repeat(64));
 const capped=checkpoint(own,[subject]);
 expect(capped.subjects[0]?.ownership).toMatchObject({omitted:b.grantCount-policy.maximumLinks,unverified:false});
 expect(capped.subjects[0]?.ownership.links).toHaveLength(policy.maximumLinks);
 const others=Array.from({length:b.extraSubjects},(_,i)=>({...subject,pid:100+i,megabytes:100-i,kind:"a".repeat(32),start:"x".repeat(64)}));
 const all=[...own,...many],subjects=[subject,...others],bounded=checkpoint(all,subjects);
 expect(bounded).toEqual(checkpoint([...all].reverse(),[...subjects].reverse()));
 expect(Buffer.byteLength(JSON.stringify(bounded))).toBeLessThanOrEqual(policy.maximumBytes);
 expect(validate(bounded),JSON.stringify(validate.errors)).toBe(true);
 expect(bounded.omittedSubjects).toBeGreaterThan(0);
 expect(bounded.omittedGrants).toBeGreaterThan(0);
 expect(bounded.subjects[0]?.ownership).toEqual({links:[],omitted:b.grantCount,unverified:false});
});

test("historical checkpoints retain their own closed format",()=>{
 const record=pressureCheckpointV2(input,"fixture"),{memory,...retained}=record,legacy={
  ...retained,version:1,
  subjects:record.subjects.map(({ownership,...subject})=>subject),
  grants:record.grants.map(({id,parentId,observedStart,...grant})=>grant),
 };
 expect(validate(legacy)).toBe(true);
 expect(validate({...legacy,version:2})).toBe(false);
 expect(validate({...record,version:1})).toBe(false);
});

for(const platform of ["darwin","win32"] as const)test(`the real checkpoint path reuses its tick's single process census on ${platform}`,async()=>{
 const directory=mkdtempSync(join(process.env.SEMIO_WARDEN_TEST_DIRECTORY??tmpdir(),"pressure-identity-"));
 try{
  const row=input.rows.find(row=>row.pid===10)!;
  const original=input.grants.find(row=>row.id==="outer")!;
  const grant=platform==="win32"?{...original,startMs:at-1000}:original;
  const owner=platform==="win32"?{...row,parent:0,start:"",elapsedSeconds:0,birthEpochMs:grant.startMs}:row;
  const start=platform==="win32"?new Date(grant.startMs!).toISOString():owner.start;
  const census=[{...owner,group:owner.pid,memoryKilobytes:128*1024,residentKilobytes:60*1024,stopped:false,command:"fixture-owner"}];
  let tables=0;
  const loop=await runHostWardenLoopV1({...TEST_WARDEN_INPUT_V1,platform,code:"fixture-checkpoint",maxTicks:1,workspaces:[],tables:{roots:[],never:[],kinds:[]},grants:()=>[grant],waiters:()=>[],ports:{
   directory,now:()=>at,mode:()=>"observe",sample:async()=>({...input.host,availableMegabytes:100,pressure:"critical"}),
   table:async()=>{tables++;return census;},sleep:async()=>{await Bun.sleep(1);},write:()=>{},
   signal:()=>{throw Error("observe mode must not signal");},
  }});
  expect(loop.ticks).toBe(1);
  expect(tables).toBe(1);
  let file:string|undefined;
  for(let poll=0;poll<30&&file===undefined;poll++){
   file=readdirSync(directory).find(name=>name.startsWith(policy.prefix+"-")&&name.endsWith(".json"));
   if(file===undefined)await Bun.sleep(4);
  }
  expect(file).toBeDefined();
  const actual=JSON.parse(readFileSync(join(directory,file!),"utf8"));
  expect(validate(actual)).toBe(true);
  expect(actual.grants).toEqual([{id:grant.id,parentId:null,pid:owner.pid,startMs:grant.startMs,observedStart:start,reservedMegabytes:grant.reservedMegabytes}]);
  expect(actual.grants[0].startMs).toBeGreaterThan(0);
  expect(actual.omittedGrants).toBe(0);
  expect(actual.memory.managed).toEqual({processes:1,missingResident:0,residentKilobytes:60*1024,overflow:false});
  const subject=actual.subjects.find((subject:{pid:number})=>subject.pid===owner.pid);
  expect(subject?.start).toBe(actual.grants[0].observedStart);
  expect(subject?.ownership).toEqual({links:[{grant:0,depth:0}],omitted:0,unverified:false});
 }finally{rmSync(directory,{recursive:true,force:true});}
});
