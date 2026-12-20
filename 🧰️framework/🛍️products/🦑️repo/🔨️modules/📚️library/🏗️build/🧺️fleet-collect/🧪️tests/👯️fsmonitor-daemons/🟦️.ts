/** 👯️ Contract: the explicit `fsmonitor-daemons` class of `repo fleet collect` ends the git file system monitor daemons that do not serve and the older ones git started twice for one repo, so at most one per repo lives; a dry run ends nothing, a settling or unreadable group stays, a daemon that survives is kept as `terminate-failed`, and the class is explicit, not routine. The decision itself is proven against the Python oracle in `🧯️daemons`.
 * @see ../../👯️fsmonitor-daemons/🟦️.ts */
import{expect,test}from"bun:test";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1 as P}from"../../🟦️.ts";
import{collectFsmonitorDaemonsV1}from"../../👯️fsmonitor-daemons/🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import type{HelperReapPortsV1}from"../../../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts";

const machine=(fail:readonly number[]=[]):Readonly<{ports:HelperReapPortsV1;ended:number[]}>=>{
 const ages:Record<number,number|undefined>={10:900_000,11:600_000,12:60_000,20:900_000,21:5_000,30:900_000,31:undefined,40:900_000,50:900_000},repos:Record<number,string>={10:"/dup",11:"/dup",12:"/dup",20:"/young",21:"/young",30:"/blind",31:"/blind",40:"/gone",50:"/one"},ended:number[]=[];
 return{ended,ports:{
  daemons:async()=>Object.keys(ages).map(pid=>({kind:"git-fsmonitor" as const,pid:Number(pid),repo:repos[Number(pid)],bytes:null})),
  runs:async repo=>repo!=="/gone",
  age:async pid=>ages[pid],
  terminate:async pid=>{ended.push(pid);return!fail.includes(pid);},
  sleep:async()=>undefined
 }};
};

test("the class is explicit and registered with a collector",()=>{
 expect([...P.explicitClasses]).toContain("fsmonitor-daemons");
 expect([...P.classes]).not.toContain("fsmonitor-daemons");
 expect([...FLEET_COLLECT_CLASSES_V1]).toContain("fsmonitor-daemons");
 expect(Object.keys(realFleetCollectorsV1({root:process.cwd(),environment:process.env} as never))).toContain("fsmonitor-daemons");
});

test("a dry run lists what would end and ends nothing",async()=>{
 const {ports,ended}=machine(),lines:string[]=[];
 const outcome=await collectFsmonitorDaemonsV1(ports,{dryRun:true,report:line=>lines.push(line)});
 expect(ended).toEqual([]);
 expect(outcome.items?.map(item=>[item.path,item.reason])).toEqual([["git fsmonitor 10: /dup","superseded"],["git fsmonitor 11: /dup","superseded"],["git fsmonitor 40: /gone","orphan"]]);
 expect(outcome.kept).toEqual([{reason:"settling",count:1,bytes:0},{reason:"single",count:1,bytes:0},{reason:"unverified",count:1,bytes:0}]);
 expect(lines.some(line=>line.includes("git fsmonitor 10: /dup"))).toBe(true);
});

test("a real run ends the superseded and orphaned daemons, keeps the newest, and keeps one that survives",async()=>{
 const {ports,ended}=machine([11]);
 const outcome=await collectFsmonitorDaemonsV1(ports,{dryRun:false,report:()=>undefined});
 expect(ended.sort((left,right)=>left-right)).toEqual([10,11,40]);
 expect(outcome.items?.map(item=>item.path)).toEqual(["git fsmonitor 10: /dup","git fsmonitor 40: /gone"]);
 expect(outcome.keptItems?.map(item=>[item.path,item.reason])).toEqual([["git fsmonitor 11: /dup","terminate-failed"],["git fsmonitor: /blind","unverified"],["git fsmonitor: /one","single"],["git fsmonitor: /young","settling"]]);
});

test("an aborted collection ends nothing",async()=>{
 const {ports,ended}=machine(),controller=new AbortController();controller.abort();
 await expect(collectFsmonitorDaemonsV1(ports,{dryRun:false,signal:controller.signal})).rejects.toBeDefined();
 expect(ended).toEqual([]);
});
