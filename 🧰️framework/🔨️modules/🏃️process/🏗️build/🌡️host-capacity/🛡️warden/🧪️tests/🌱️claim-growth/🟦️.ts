import{expect,test}from"bun:test";
import{claimGrowthWardenV1,type HostWardenRowV1,type HostWardenSubjectV1,type HostWardenPolicyV1}from"../../🟦️.ts";
import fixture from "./🔣️.json";

const row=([pid,parent]:readonly number[]):HostWardenRowV1=>({pid:pid!,parent:parent!,group:pid!,memoryKilobytes:1024,stopped:false,elapsedSeconds:600,start:"Sun Nov 29 15:30:00 2026",command:"bun"});
const subject=(extra:Partial<HostWardenSubjectV1>&Pick<HostWardenSubjectV1,"pid"|"megabytes">):HostWardenSubjectV1=>({id:"p"+extra.pid,kind:"graph-worker",rank:50,elapsedSeconds:600,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,...extra});

test("a running tree that outgrows its grants is claimed for the difference by the topmost grower",()=>{
 const rows=fixture.rows.map(row);
 for(const entry of fixture.cases)expect(claimGrowthWardenV1(fixture.policy as unknown as HostWardenPolicyV1,rows,entry.subjects.map(item=>subject(item as never))).map(claim=>({pid:claim.subject.pid,megabytes:claim.megabytes})),entry.name).toEqual(entry.claims);
});
