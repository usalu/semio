/** 🌫️ Contract (incident 2026-12-15, the background readiness build held a run-many grant of 6433 MB for over an hour while the memory warden ended the driver of a foreground build above its 1221 MB grant): a subject under a speculative grant is never sheltered by it and is the first victim of the danger cancel and of the memory safety law, before any run of the foreground; the grant row marks it through the ladder sidecar and the mark reaches every process below the holder.
 * @see ../../🟦️.ts
 * @see ../../🪓️memory-safety/🟦️.ts */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {decideHostWardenV1,grantedWardenSubjectsV1,HOST_WARDEN_POLICY_V1,type HostWardenHostV1,type HostWardenRowV1,type HostWardenSubjectV1} from "../../🟦️.ts";
import {decideHostMemorySafetyV1} from "../../🪓️memory-safety/🟦️.ts";
import {HOST_GRANT_LADDER_SUFFIX_V1} from "../../../🧗️ladder/🟦️.ts";
import {readHostWardenGrantsV1} from "../../🔁️loop/🟦️.ts";

const policy=HOST_WARDEN_POLICY_V1,previous={level:"calm" as const,calmTicks:0};
const host=(availableMegabytes:number):HostWardenHostV1=>({totalMegabytes:16384,availableMegabytes,swapUsedMegabytes:7000,swapOutMegabytesPerSecond:705,compressedMegabytes:3000,compressedOwnedMegabytes:9000,pressure:"critical",swapFreeMegabytes:500,swapVolumeFreeMegabytes:40000} as HostWardenHostV1);
const subject=(pid:number,megabytes:number,elapsedSeconds:number,extra:Partial<HostWardenSubjectV1>):HostWardenSubjectV1=>({id:`p${pid}`,pid,kind:"script",rank:50,elapsedSeconds,megabytes,suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:true,...extra});
const foreground=()=>subject(64267,1900,3600,{grantMegabytes:1221}),background=()=>subject(27655,900,4000,{grantMegabytes:6433,speculative:true});

test("at danger the speculative subject within its grant goes before the foreground driver above its grant",()=>{
 const cancels=decideHostWardenV1(policy,host(300),[foreground(),background()],previous).actions.filter(action=>action.action==="cancel").map(action=>action.id);
 expect(cancels[0]).toBe("p27655");
});

test("without the mark the same subject is sheltered by its grant and the foreground driver goes first",()=>{
 const cancels=decideHostWardenV1(policy,host(300),[foreground(),{...background(),speculative:undefined}],previous).actions.filter(action=>action.action==="cancel").map(action=>action.id);
 expect(cancels[0]).toBe("p64267");
});

test("the memory safety law ends the speculative subject first, inside its grant or not",()=>{
 const law=decideHostMemorySafetyV1(policy,host(300),[foreground(),background()],{swapSustained:true});
 expect(law.terminate[0]?.id).toBe("p27655");
});

test("the mark of a speculative grant reaches the processes below its holder and no other",()=>{
 const row=(pid:number,parent:number):HostWardenRowV1=>({pid,parent,group:pid,memoryKilobytes:1024*512,stopped:false,elapsedSeconds:600,start:`s${pid}`,command:`c${pid}`});
 const rows=[row(10,1),row(11,10),row(20,1),row(21,20)],subjects=[11,21].map(pid=>subject(pid,512,600,{}));
 const marked=grantedWardenSubjectsV1(rows,subjects,[{id:"a",pid:10,reservedMegabytes:2048,speculative:true},{id:"b",pid:20,reservedMegabytes:2048}],Date.now());
 expect(marked.find(row=>row.pid===11)?.speculative).toBe(true);
 expect(marked.find(row=>row.pid===21)?.speculative).toBeUndefined();
});

test("the grant reader marks speculation from the validated ladder sidecar",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"warden-spec-")),grants=join(root,"grants");
 try{
  mkdirSync(grants);mkdirSync(join(root,"warden"));
  const write=(id:string,priority:"batch"|"speculative"="batch")=>{
   writeFileSync(join(grants,id+".json"),JSON.stringify({id,operation:"run-many",jobs:6,cpu:6,reservedMegabytes:6433,admittedAtMs:1,observedMegabytes:null,pid:99,startMs:1,bootAtMs:1,priority}));
  };
  write("quiet0000000000000000a");write("plain0000000000000000b");write("badinline000000000000c","speculative");
  writeFileSync(join(grants,"quiet0000000000000000a"+HOST_GRANT_LADDER_SUFFIX_V1),JSON.stringify({priority:"speculative"}));
  const read=readHostWardenGrantsV1(join(root,"warden"));
  expect(read.find(grant=>grant.id==="quiet0000000000000000a")?.speculative).toBe(true);
  expect(read.find(grant=>grant.id==="plain0000000000000000b")?.speculative).toBeUndefined();
  expect(read.find(grant=>grant.id==="badinline000000000000c")?.speculative).toBeUndefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
