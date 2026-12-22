import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createCargoOverheadSamplerV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("direct Cargo reserves owner and wrapper footprints once with per-process RSS fallback",async()=>{
 const database=new Database(":memory:");
 try{
  let lastChildKiB=0,row=fixture.cases[0]!;
  const sampler=createCargoOverheadSamplerV1(fixture.root,async()=>row.rows.map(([pid,ppid,kilobytes])=>({pid:pid!,ppid:ppid!,kilobytes:kilobytes!,name:"controlled",command:"controlled"})),()=>row.processKiB*1024,async members=>{
   const owned=new Set(members.map(member=>member.pid));
   return new Map((row.footprints??[]).filter(([pid])=>owned.has(pid!)).map(([pid,kilobytes])=>[pid!,kilobytes!*1024]));
  });
  const oracle=database.query(`WITH RECURSIVE processes(pid,ppid,rss) AS (
   SELECT json_extract(value,'$[0]'),json_extract(value,'$[1]'),json_extract(value,'$[2]') FROM json_each(?1)
  ), owned(pid,ppid,rss) AS (
   SELECT * FROM processes WHERE pid=?2 UNION ALL SELECT processes.* FROM processes JOIN owned ON processes.ppid=owned.pid
  ), charges(pid,bytes) AS (
   SELECT json_extract(value,'$[0]'),json_extract(value,'$[1]') FROM json_each(?6)
  ), sample AS (
   SELECT CASE WHEN count(*)=0 THEN ?4 ELSE sum(CASE WHEN owned.pid<>?2 AND ppid NOT IN (SELECT value FROM json_each(?3)) THEN coalesce(bytes,rss) ELSE 0 END) END AS children,
    coalesce(max(CASE WHEN owned.pid=?2 THEN bytes END),max(?5,coalesce(max(CASE WHEN owned.pid=?2 THEN rss END),0))) AS owner
   FROM owned LEFT JOIN charges USING(pid)
  ) SELECT children,children+owner AS total FROM sample`);
  const admitted=database.query("select ?1+?2*1024<=?3*1024 as fits");
  for(row of fixture.cases){
   const {children,total}=oracle.get(JSON.stringify(row.rows),fixture.root,JSON.stringify(row.schedulers),lastChildKiB,row.processKiB,JSON.stringify(row.footprints??[])) as {children:number;total:number};
   lastChildKiB=children;
   expect(total,row.name).toBe(row.expectedKiB);
   const sampled=await sampler(row.schedulers);
   expect(sampled,row.name).toBe(total*1024);
   const final=row.strictFinal;
   if(final){
    expect(Boolean((admitted.get(total,final.predictedMiB,final.grantMiB) as {fits:number}).fits),row.name).toBe(final.fits);
    expect(sampled+final.predictedMiB*1048576<=final.grantMiB*1048576,row.name).toBe(final.fits);
   }
  }
 }finally{database.close();}
});
