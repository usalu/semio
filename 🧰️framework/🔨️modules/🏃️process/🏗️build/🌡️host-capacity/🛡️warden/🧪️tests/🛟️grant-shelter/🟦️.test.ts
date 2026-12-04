import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {decideHostWardenV1,HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import fixture from "./🔣️.json";

const policy=HOST_WARDEN_POLICY_V1,subjectOf=(megabytes:number,grant:number|null,extra:Record<string,unknown>={})=>({...fixture.subject,megabytes,...grant===null?{}:{grantMegabytes:grant},...extra}) as HostWardenSubjectV1;

test("the cap of a claimed subject is the host cap share (its owner judges it), the static cap holds for the others",()=>{
 const db=new Database(":memory:");
 try{
  const oracle=db.query("select ?1 > case when ?3 is null then min(?2, cast(?4 * ?5 / 10000 as integer)) else cast(?4 * ?5 / 10000 as integer) end as over");
  for(const item of fixture.cap){
   const expected=oracle.get(item.megabytes,fixture.subject.capMegabytes,item.grant,fixture.total,policy.capMaximumBasisPoints) as {over:number};
   const decision=decideHostWardenV1(policy,fixture.calm as HostWardenHostV1,[subjectOf(item.megabytes,item.grant)],{level:"calm",calmTicks:policy.calmTicks});
   expect(Boolean(expected.over),item.name).toBe(item.cancel);
   expect(decision.actions.some(action=>action.reason==="cap"),item.name).toBe(item.cancel);
  }
 }finally{db.close();}
});

test("an acute swap alarm with room above the guard line never cancels a worker within its grant",()=>{
 for(const item of fixture.acute.cases){
  const host={...fixture.acute.host,availableMegabytes:item.available} as HostWardenHostV1,paused=subjectOf(item.megabytes,item.grant,{suspended:true,suspendedSeconds:policy.pauseDeadlineSeconds+policy.suspendMaximumSeconds});
  const decision=decideHostWardenV1(policy,host,[paused],{level:"danger",calmTicks:0});
  expect(decision.actions.some(action=>action.action==="cancel"),item.name).toBe(item.cancel);
 }
});

const crisis={...fixture.acute.host,availableMegabytes:600,pressure:"critical"} as HostWardenHostV1,victims=(subjects:readonly HostWardenSubjectV1[])=>decideHostWardenV1(policy,crisis,subjects,{level:"danger",calmTicks:0}).actions.filter(action=>action.reason==="danger").map(action=>`${action.action}:${action.id}`);

test("at danger a big process within its grant is spared while an over-grant, an ungranted or an unadmitted one frees the memory",()=>{
 const inside=subjectOf(2494,4446,{id:"inside",pid:30}),over=subjectOf(3000,800,{id:"over",pid:31}),ungranted=subjectOf(3000,null,{id:"ungranted",pid:32});
 expect(victims([inside,over])).toEqual(["cancel:over"]);
 expect(victims([inside,ungranted])).toEqual(["cancel:ungranted"]);
 expect(victims([over,inside])).toEqual(["cancel:over"]);
 expect(victims([subjectOf(900,800,{id:"small",pid:33}),inside])).toEqual(["cancel:small","suspend:inside"]);
});

test("at danger the over-grant victims go by the largest overshoot first, not by size",()=>{
 const wide=subjectOf(1300,300,{id:"wide",pid:40}),tall=subjectOf(2000,1900,{id:"tall",pid:41});
 expect(victims([tall,wide])[0]).toBe("cancel:wide");
});

test("at danger a process within its grant is suspended (resumable) before any cancel, and cancelled only when it stayed suspended for the pause deadline and nothing else frees enough",()=>{
 const inside=subjectOf(2494,4446,{id:"inside",pid:30});
 expect(victims([inside])).toEqual(["suspend:inside"]);
 expect(victims([{...inside,suspended:true,suspendedSeconds:5}])).toEqual([]);
 expect(victims([{...inside,suspended:true,suspendedSeconds:policy.pauseDeadlineSeconds}])).toEqual(["cancel:inside"]);
});

test("a granted worker within its grant survives a kernel pressure critical while the host has the memory to give",()=>{
 for(const item of fixture.critical.cases){
  const subject=subjectOf(item.megabytes,item.grant,{suspended:item.suspended,suspendedSeconds:item.suspended?policy.pauseDeadlineSeconds+policy.suspendMaximumSeconds:0}),host={...fixture.critical.host,availableMegabytes:item.available} as HostWardenHostV1;
  const actions=decideHostWardenV1(policy,host,[subject],{level:"danger",calmTicks:0}).actions.filter(action=>action.id===subject.id).map(action=>action.action);
  expect(actions.includes("cancel"),item.name).toBe(item.cancel);
  expect(actions.includes("suspend"),item.name).toBe(item.suspend);
 }
});
