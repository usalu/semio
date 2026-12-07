import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync,type PathLike} from "node:fs";
import {join} from "node:path";
import {captureHostGrantFenceV1,holdsHostLockV1,releaseHostLockV1,takeHostLockV1,writeGrantV1} from "../../🟦️.ts";
import {readHostCapacityPolicyV1} from "../../../📏️decision/🟦️.ts";
import {churnProtocolV1} from "../../../../../../📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import policy from "../../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./publication.json" with {type:"json"};
import roster from "./roster.json" with {type:"json"};
import decision from "../../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};

const scratch=process.env.SEMIO_TEST_ARTIFACT_DIR;
test.skipIf(!scratch)("a sharing violation leaves the previous grant readable until exact replacement",async()=>{
 const database=new Database(":memory:"),limit=churnProtocolV1().profiles.read;
 const capacity=readHostCapacityPolicyV1(decision.policy);
 const oracle=database.query(`WITH RECURSIVE attempts(i) AS (SELECT 0 UNION ALL SELECT i+1 FROM attempts WHERE i+1<?3 AND ?2 IS NULL AND CASE WHEN ?1='win32' THEN json_extract(?4,'$['||i||']') IN ('EBUSY','EPERM','EACCES') ELSE 0 END) SELECT COUNT(*) AS attempts,json_extract(?4,'$['||MAX(i)||']') IS NULL AS settle FROM attempts`);
 try{
  for(const row of fixture.cases){
   const root=mkdtempSync(join(scratch!,"grant-")),directory=join(root,"grants");mkdirSync(directory);
   try{
    const format=join(directory,`${roster.owner.id}.format`),file=join(directory,`${roster.owner.id}.json`),formatText=JSON.stringify({format:policy.definitions.Protocol.const.grantFormat});
    const previous={...roster.owner,reservedMegabytes:384},next={...previous,reservedMegabytes:768};
    writeFileSync(format,formatText);writeFileSync(file,JSON.stringify(previous));
    const abort=new AbortController(),reason=Error(row.interruption??"locked"),delays:number[]=[],at=Date.now(),pid=process.pid;
    expect(takeHostLockV1(root,at,capacity,pid)).toBe(true);
    const fence=captureHostGrantFenceV1(root,pid),staged=new Map<PathLike,PathLike>();
    let attempts=0,settled=false,failure:unknown;
    try{
     await writeGrantV1(root,next as never,{platform:row.platform,signal:abort.signal,check:()=>{if(!fence.holds())throw reason;},sleep:async milliseconds=>{
      delays.push(milliseconds);if(row.interruption==="cancel")abort.abort(reason);
      if(row.interruption==="custody"){
       const later=at+capacity.wait.lockStaleMilliseconds+1;
       expect(takeHostLockV1(root,later,capacity,pid)).toBe(false);
       expect(holdsHostLockV1(root,pid)).toBe(true);
       releaseHostLockV1(root,pid);
       expect(takeHostLockV1(root,later,capacity,pid)).toBe(true);
      }
     },replace:(from,to)=>{
      expect(readFileSync(file,"utf8"),row.name).toBe(JSON.stringify(previous));
      expect(readFileSync(format,"utf8"),row.name).toBe(formatText);
      const prior=staged.get(to);
      if(prior!==undefined)expect(from,row.name).toBe(prior);
      else staged.set(to,from);
      if(to===(row.file==="format"?format:file)){
       const code=row.spikes[attempts++];if(code)throw Object.assign(Error(code),{code});
      }
      renameSync(from,to);
     }});
     settled=true;
    }catch(error){failure=error;}
    expect(oracle.get(row.platform,row.interruption,limit.maximumAttempts,JSON.stringify(row.spikes)),row.name).toEqual({attempts:row.attempts,settle:Number(row.settle)});
    expect({attempts,settled},row.name).toEqual({attempts:row.attempts,settled:row.settle});
    expect(delays,row.name).toEqual(limit.backoffMs.slice(0,row.interruption?1:row.attempts-1));
    if(row.interruption)expect(failure,row.name).toBe(reason);
    fence.release();
    expect(holdsHostLockV1(root,pid),row.name).toBe(row.interruption==="custody");
    expect(readFileSync(file,"utf8"),row.name).toBe(JSON.stringify(row.settle?next:previous));
    expect(readdirSync(directory).sort(),row.name).toEqual([`${roster.owner.id}.format`,`${roster.owner.id}.json`]);
   }finally{releaseHostLockV1(root,process.pid);rmSync(root,{recursive:true,force:true});}
  }
 }finally{database.close();}
});
