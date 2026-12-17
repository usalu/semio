import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import declared from "../../🧬️schema/🔣️.json" with {type:"json"};
import {collectInOrderV1,DISK_WRITERS_V1,requireDiskWritersV1} from "../../🟦️.ts";
import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

test("the pressure registry keeps only callable collectors",()=>{
 const accepts=new Ajv({strict:true}).compile(declared.definitions.Writer);
 expect(requireDiskWritersV1().every(row=>accepts(row))).toBe(true);
 expect(DISK_WRITERS_V1.find(row=>row.id==="source-snapshots")?.collector).toBe("snapshot-lanes");
 expect(DISK_WRITERS_V1.find(row=>row.id==="graph-serving-copy")).toMatchObject({collector:"manual",relief:"none"});
 expect(DISK_WRITERS_V1.find(row=>row.id==="image-slack")).toBeUndefined();
 expect(accepts({...DISK_WRITERS_V1[0],collector:"image-reset"})).toBe(false);
});

test("scoped directory relief follows volume pressure and cancellation",async()=>{
 using sql=new Database(":memory:");
 const select=sql.query("select case when ?1=0 and ?2=0 then 'cargo-store' end area, case when ?2=1 then ?3 else ?3+?4 end free");
 const rows=DISK_WRITERS_V1.filter(row=>row.id==="cargo-incremental"||row.id==="compile-caches");
 for(const data of cases){
  const oracle=select.get(Number(data.imageBacked),Number(data.cancelled),data.freeBytes,data.freedBytes) as {area:string|null;free:number};
  expect({area:oracle.area,free:oracle.free}).toEqual({area:data.area,free:data.nextFreeBytes});
  const signal=new AbortController();
  if(data.cancelled)signal.abort(Error("fixture cancelled"));
  let free=data.freeBytes;
  const calls:Array<{area:string|null;need:number|undefined;dryRun:boolean|undefined}>=[];
  const writers=realDiskWritersV1({workspace:"/fixture",home:"/fixture",tmp:"/fixture",uid:1,environment:{},imageBacked:data.imageBacked,dryRun:data.dryRun,ledger:async(actual,need,area,dryRun)=>{
   actual?.throwIfAborted();
   calls.push({area:area??null,need,dryRun});
   free+=data.freedBytes;
  }},rows);
  const facts=()=>({partition:"fixture",totalBytes:100,freeBytes:free});
  const steps:Parameters<typeof collectInOrderV1>[0]["steps"]=[];
  const run=collectInOrderV1({facts,current:facts(),targetFreeBytes:data.targetFreeBytes,writers,language:"en",signal:signal.signal,steps});
  if(data.cancelled)await expect(run).rejects.toThrow("fixture cancelled");
  else await run;
  const first={area:data.area,need:data.targetFreeBytes-data.freeBytes,dryRun:data.dryRun};
  expect(calls,data.id).toEqual(data.cancelled?[]:data.dryRun?[first,{...first,area:null}]:[first]);
  expect(free,data.id).toBe(data.nextFreeBytes);
 }
});
