/** 🧹️ Contract: the steady-state retention keeps the 3 most recently used lanes and retires every other lane that is quiet, unleased and has no process standing in it, whatever the free space; checked against a SQLite model.
 * @see ../../🪨️lane-store/🟦️.ts snapshotPruneIdleV1 */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import vectors from "./idle-lanes.vectors.json" with {type:"json"};
import {snapshotPruneIdleV1,snapshotPruneV1} from "../../🪨️lane-store/🟦️.ts";
import {snapshotFolderHeldV1} from "../../🧹️lanes/🏃️held.ts";

const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const scratch=(run:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"semio-idle-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};

test("the declared policy carries the steady-state numbers of the vectors",()=>{
 expect(policy.storage.idleMinutes).toBe(vectors.idleMinutes);expect(policy.storage.recentLanes).toBe(vectors.recentLanes);
});

test("idle retention matches the SQLite model and never touches a leased lane or a lane a process stands in",scratch(async directory=>{
 const base=join(directory,"base"),now=Date.now(),db=new Database(":memory:");
 try{
  for(const lane of vectors.lanes){
   write(join(base,lane.name,"marker"),lane.name);write(join(base,lane.name+".lane.json"),'{"generation":1}');
   const at=new Date(now-lane.minutes*60_000);utimesSync(join(base,lane.name+".lane.json"),at,at);utimesSync(join(base,lane.name),at,at);
   if(lane.leased)write(join(base,lane.name+".lock/owner"),String(process.ppid));
  }
  const expected=(db.query("with lanes as (select json_extract(value,'$.name') name, json_extract(value,'$.minutes') minutes, json_extract(value,'$.leased') leased, json_extract(value,'$.standing') standing from json_each(?1) where json_extract(value,'$.name')<>'main'), ranked as (select *, row_number() over (order by minutes) place from lanes) select name from ranked where place>?2 and minutes>=?3 and not leased and not standing order by name").all(JSON.stringify(vectors.lanes),vectors.recentLanes,vectors.idleMinutes) as {name:string}[]).map(row=>row.name);
  expect(expected).toEqual(vectors.expected);
  const standing=vectors.lanes.filter(lane=>lane.standing).map(lane=>join(base,lane.name,"src"));
  const gone=await snapshotPruneIdleV1(base,now,policy as never,{held:snapshotFolderHeldV1(standing)});
  expect([...gone].sort()).toEqual(expected);
 }finally{db.close();}
}));

test("a lane a process stands in is skipped even by the age cap",scratch(async directory=>{
 const base=join(directory,"base");
 write(join(base,"old/marker"),"x");write(join(base,"old.lane.json"),"{}");
 const at=new Date(Date.now()-72*3600_000);utimesSync(join(base,"old.lane.json"),at,at);utimesSync(join(base,"old"),at,at);
 expect(await snapshotPruneV1(base,Date.now(),policy as never,{held:snapshotFolderHeldV1([join(base,"old")])})).toEqual([]);
 expect(await snapshotPruneV1(base,Date.now(),policy as never,{held:snapshotFolderHeldV1([])})).toEqual(["old"]);
}));
