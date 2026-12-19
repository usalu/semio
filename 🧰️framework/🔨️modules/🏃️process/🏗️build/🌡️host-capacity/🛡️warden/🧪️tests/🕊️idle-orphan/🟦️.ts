import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {HOST_WARDEN_POLICY_V1,idleOrphanWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const policy={...HOST_WARDEN_POLICY_V1,unadmittedIdleSeconds:7200};

test("only an exact childless orphan whose CPU remains unchanged may release its claim",()=>{
 const db=new Database(":memory:");
 try{
  for(const entry of fixture){
   const row={pid:31,parent:1,group:31,memoryKilobytes:4096,stopped:false,elapsedSeconds:7500,cpuSeconds:1,start:"earlier",command:"fixture"} satisfies HostWardenRowV1;
   const subject={id:"31.earlier",pid:31,start:"earlier",kind:"script",rank:0,elapsedSeconds:7500,megabytes:4,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false,admission:4} satisfies HostWardenSubjectV1;
   const history=new Map(),sample={...row,parent:entry.parent??row.parent,start:entry.start??row.start,cpuSeconds:entry.cpu??row.cpuSeconds,stopped:entry.stopped??false},subjects=[{...subject,service:entry.service??false}];
   expect(idleOrphanWardenRootsV1(history,[row],[subject],0,policy)).toEqual([]);
   const rows=entry.child?[sample,{...row,pid:32,parent:31}]:[sample];
   const found=idleOrphanWardenRootsV1(history,rows,subjects,entry.at,policy);
   const answer=db.query("SELECT ?1=1 AND ?2=1 AND ?3='earlier' AND ?4=0 AND ?5=0 AND ?6=0 AND ?7>=7200000 AS idle").get(sample.parent,sample.cpuSeconds,sample.start,Number(sample.stopped),Number(entry.child??false),Number(entry.service??false),entry.at) as {idle:number};
   expect(found.length===1,entry.name).toBe(Boolean(answer.idle));
   expect(found.length===1,entry.name).toBe(entry.idle);
   if(found.length)expect(found[0]!.kill).toBe(false);
  }
 }finally{db.close();}
});
