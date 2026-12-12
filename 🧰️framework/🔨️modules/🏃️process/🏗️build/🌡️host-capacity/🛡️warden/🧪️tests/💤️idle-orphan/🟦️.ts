import{expect,test}from"bun:test";
import{HOST_WARDEN_POLICY_V1,idleOrphanWardenRootsV1,type HostWardenRowV1,type HostWardenSubjectV1}from"../../🟦️.ts";

const DUMMY="bun -e setInterval(()=>{},1000)";
const row=(pid:number,parent:number,command:string,cpuSeconds:number|null=0):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:30*1024,stopped:false,elapsedSeconds:600,...cpuSeconds===null?{}:{cpuSeconds},start:`s${pid}`,command});
const root=(pid:number):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind:"bun-eval",rank:53,elapsedSeconds:600,megabytes:30,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,admission:512});
const policy={...HOST_WARDEN_POLICY_V1,unadmittedIdleSeconds:120,unadmittedIdleCpuSeconds:1};
const window=(rows:(at:number)=>readonly HostWardenRowV1[],subjects:readonly HostWardenSubjectV1[],times:readonly number[])=>{const history=new Map<string,Readonly<{atMs:number;cpuSeconds:number}>>();return times.map(at=>idleOrphanWardenRootsV1(history,rows(at),subjects,at,policy));};

test("an orphan root whose tree used no processor time over the window is idle, and only the known test dummy is to be killed",()=>{
 const found=window(()=>[row(1,0,"/sbin/launchd"),row(20,1,DUMMY),row(21,1,"bun -e serve()")],[root(20),root(21)],[0,60000,120000]);
 expect(found[0]).toEqual([]);
 expect(found[1]).toEqual([]);
 expect(found[2].map(entry=>[entry.subject.pid,entry.kill,entry.idleSeconds])).toEqual([[20,true,120],[21,false,120]]);
});

test("a tree that used processor time restarts the window and is not idle; the kill pattern matches the dummy form only",()=>{
 const found=window(at=>[row(1,0,"/sbin/launchd"),row(20,1,DUMMY,at/1000*0.5)],[root(20)],[0,60000,119000,180000,239000,300000]);
 expect(found.map(entry=>entry.length)).toEqual([0,0,0,0,0,0]);
 const pattern=new RegExp(policy.unadmittedIdleKillPattern,"u");
 expect(pattern.test(DUMMY)).toBe(true);
 expect(pattern.test("/opt/bin/bun --eval setInterval(()=>{}, 1000)")).toBe(true);
 expect(pattern.test("bun -e setInterval(()=>{},1000); work()")).toBe(false);
 expect(pattern.test("bun run serve")).toBe(false);
});

test("a root with a live parent, a tree below it that is busy or a tree of unknown processor time is never idle",()=>{
 const live=window(()=>[row(1,0,"/sbin/launchd"),row(10,1,"zsh"),row(20,10,DUMMY)],[root(20)],[0,200000]);
 expect(live[1]).toEqual([]);
 const busy=window(at=>[row(1,0,"/sbin/launchd"),row(20,1,DUMMY),row(21,20,"child",at/1000)],[root(20)],[0,200000]);
 expect(busy[1]).toEqual([]);
 const unknown=window(()=>[row(1,0,"/sbin/launchd"),row(20,1,DUMMY,null)],[root(20)],[0,200000]);
 expect(unknown[1]).toEqual([]);
});

test("a root that is no longer unadmitted is forgotten, so a new life of the pid starts a new window",()=>{
 const history=new Map<string,Readonly<{atMs:number;cpuSeconds:number}>>(),rows=[row(1,0,"/sbin/launchd"),row(20,1,DUMMY)];
 idleOrphanWardenRootsV1(history,rows,[root(20)],0,policy);
 expect(history.size).toBe(1);
 idleOrphanWardenRootsV1(history,rows,[],100000,policy);
 expect(history.size).toBe(0);
 expect(idleOrphanWardenRootsV1(history,rows,[root(20)],200000,policy)).toEqual([]);
});
