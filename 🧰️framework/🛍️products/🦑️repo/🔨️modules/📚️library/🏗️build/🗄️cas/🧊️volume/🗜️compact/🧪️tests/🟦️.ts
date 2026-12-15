import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {casVolumeImageV1,casVolumeRunV1,ensureCasVolumeV1} from "../../🟦️.ts";
import {casVolumePhysicalBytesV1} from "../../📏️physical/🟦️.ts";
import {CAS_VOLUME_COMPACT_V1,casVolumeCompactRequestPathV1,casVolumeCompactTextV1,casVolumeCompactV1,compactCasVolumeV1,readCasVolumeCompactRequestV1,requestCasVolumeCompactionV1} from "../🟦️.ts";
import vectors from "./🧫️vectors.json" with {type:"json"};

const scratch:string[]=[],directory=()=>{const made=mkdtempSync(join(tmpdir(),"cas-compact-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const quiet=new AbortController();

test("the table of vectors holds and the independent python oracle answers the same",()=>{
 expect(vectors.policy).toEqual({lowMarginBytes:CAS_VOLUME_COMPACT_V1.lowMarginBytes,cooldownSeconds:CAS_VOLUME_COMPACT_V1.cooldownSeconds});
 for(const row of vectors.cases)expect(casVolumeCompactV1(row.facts),row.name).toEqual({wanted:row.wanted,reason:row.reason as never});
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🧫️vectors.json")],{encoding:"utf8"});
 expect(run.status).toBe(0);expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>casVolumeCompactV1(row.facts)));
});

test("every line exists in English and German",()=>{
 expect(casVolumeCompactTextV1("compacted",{root:"/r",freed:1,before:2,after:1})).toMatch(/gave back 1 GiB.* \/ .*zurueckgegeben/u);
 expect(casVolumeCompactTextV1("held",{root:"/r",message:"busy"})).toContain(" / ");
});

test("without an elastic volume or off macOS nothing runs",async()=>{
 const base=directory(),root=join(base,"cas"),commands:string[]=[];
 const ports={run:async(program:string)=>{commands.push(program);},say:()=>undefined,signal:quiet.signal};
 expect((await compactCasVolumeV1(root,ports,{always:true})).state).toBe("absent");
 mkdirSync(casVolumeImageV1(root));writeFileSync(join(casVolumeImageV1(root),"Info.plist"),"x");
 expect((await compactCasVolumeV1(root,ports,{always:true,platform:"linux"})).state).toBe("absent");
 expect(commands).toEqual([]);
});

test.skipIf(process.platform!=="darwin")("on macOS an idle volume gives its freed bands back to the host and is attached again; a held volume is left alone",async()=>{
 const base=directory(),root=join(base,"cas"),lines:string[]=[];
 const real={run:casVolumeRunV1,say:(line:string)=>lines.push(line),signal:quiet.signal};
 try{
  await ensureCasVolumeV1(root,real,{capacityBytes:1024*1048576});
  const big=join(root,"big");
  spawnSync("dd",["if=/dev/urandom","of="+big,"bs=1m","count=80"]);
  const grown=casVolumePhysicalBytesV1(casVolumeImageV1(root));expect(grown).toBeGreaterThan(60*1048576);
  rmSync(big);
  const holder=Bun.spawn(["sh","-c","cd "+JSON.stringify(root)+" && exec sleep 60"]);
  try{expect((await compactCasVolumeV1(root,real,{always:true})).state).toBe("held");expect(existsSync(root)).toBe(true);}finally{holder.kill();await holder.exited;}
  const outcome=await compactCasVolumeV1(root,real,{always:true});
  expect(outcome.state).toBe("compacted");expect(outcome.freedBytes).toBeGreaterThan(30*1048576);
  expect(casVolumePhysicalBytesV1(casVolumeImageV1(root))).toBeLessThan(grown);
  expect(existsSync(join(root,".fseventsd","no_log"))).toBe(true);
  expect(lines.some(line=>line.includes("gave back")&&line.includes("zurueckgegeben"))).toBe(true);
  expect((await compactCasVolumeV1(root,real,{nowMs:Date.now()+1000})).state).toMatch(/roomy|cooldown/u);
 }finally{await casVolumeRunV1("/usr/bin/hdiutil",["detach",root],quiet.signal).catch(()=>undefined);}
},180000);

test("the disk-recovery side only requests a compaction (a file with the numbers that decided it) and never detaches anything; the sidecar side refuses while another compaction holds the lock",async()=>{
 const base=directory(),root=join(base,"cas"),GiB=1073741824;mkdirSync(join(base,"cas.sparsebundle"),{recursive:true});writeFileSync(join(base,"cas.sparsebundle","Info.plist"),"x");
 const commands:string[]=[],ports={run:async(program:string,args:readonly string[])=>{commands.push(`${program} ${args.join(" ")}`);},say:()=>undefined,signal:quiet.signal};
 const roomy=requestCasVolumeCompactionV1(root,{platform:"darwin",host:{free:129*GiB,floor:92*GiB}});
 expect(roomy.state).toBe("roomy");expect(existsSync(casVolumeCompactRequestPathV1(root))).toBe(false);
 const low=requestCasVolumeCompactionV1(root,{platform:"darwin",host:{free:100*GiB,floor:92*GiB},nowMs:5});
 expect(low.state).toBe("requested");
 expect(readCasVolumeCompactRequestV1(root)).toEqual({version:1,atMs:5,hostFreeBytes:100*GiB,hostFloorBytes:92*GiB,marginBytes:8*GiB,lowMarginBytes:CAS_VOLUME_COMPACT_V1.lowMarginBytes});
 expect(commands,"requesting never touches the volume").toEqual([]);
 writeFileSync(root+CAS_VOLUME_COMPACT_V1.lockSuffix,String(process.pid));
 expect((await compactCasVolumeV1(root,ports,{always:true,platform:"darwin"})).state,"a live lock holds the second compaction").toBe("held");
 expect(commands).toEqual([]);expect(readFileSync(root+CAS_VOLUME_COMPACT_V1.lockSuffix,"utf8"),"the lock of another is left alone").toBe(String(process.pid));
 expect(requestCasVolumeCompactionV1(join(directory(),"cas"),{platform:"darwin",host:{free:1,floor:1}}).state).toBe("absent");
});

test("every detach, compact and attach of the volume is logged with its caller next to the volume, other programs are not",async()=>{
 const base=directory(),root=join(base,"cas");
 await casVolumeRunV1("/nonexistent/hdiutil",["detach",root],quiet.signal).catch(()=>undefined);
 await casVolumeRunV1("/nonexistent/hdiutil",["info"],quiet.signal).catch(()=>undefined);
 await casVolumeRunV1("/nonexistent/other",["detach",root],quiet.signal).catch(()=>undefined);
 const lines=readFileSync(root+".volume-calls.log","utf8").trim().split("\n");
 expect(lines.length).toBe(1);expect(lines[0]).toContain(`pid ${process.pid} ppid ${process.ppid} parent "`);expect(lines[0]).toContain(`/nonexistent/hdiutil detach ${root} at `);
});
