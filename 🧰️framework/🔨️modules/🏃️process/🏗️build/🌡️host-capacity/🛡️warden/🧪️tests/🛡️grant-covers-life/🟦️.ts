import{expect,test}from"bun:test";
import{unadmittedWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";

const row=(pid:number,parent:number,command:string):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:380000,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command});
const subject=(pid:number,parent:number,extra:Partial<HostWardenSubjectV1>={}):HostWardenSubjectV1=>({id:"p"+pid,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:370,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,parent,admission:512,...extra}as HostWardenSubjectV1);

test("a planner is admitted while a grant is on its wrapper, on itself, below it; it is unadmitted only when none ever was",()=>{
 const rows=[row(1,0,"/sbin/launchd"),row(10,1,"repo service host run"),row(11,10,"bun --eval"),row(12,11,"bun --eval slice")],host=[subject(11,10)],pids=(grants:readonly number[],subjects:readonly HostWardenSubjectV1[]=host)=>unadmittedWardenRootsV1(rows,subjects,grants.map(pid=>({pid}))).map(found=>found.pid);
 expect(pids([10])).toEqual([]);
 expect(pids([11])).toEqual([]);
 expect(pids([12])).toEqual([]);
 expect(pids([],[subject(11,10,{grantMegabytes:1536})])).toEqual([]);
 expect(pids([])).toEqual([11]);
});
