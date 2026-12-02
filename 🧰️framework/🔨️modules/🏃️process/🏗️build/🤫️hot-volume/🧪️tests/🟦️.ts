/** 🤫️ Contract: the machine state lives on a volume whose file event log is switched off; the decision is a table (language-agnostic fixture, independent Python oracle), a mount of its own is silenced in place and idempotently, the system data volume gets a bilingual instruction and the closed commands of a volume of its own, every other platform does nothing.
 * @see ../🧬️schema/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,lstatSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};
import{HOT_VOLUME_PROTOCOL_V1,decideHotVolumeV1,ensureHotVolumeSilenceV1,hotVolumeProvisionPlanV1,mountOfDirectoryV1,readHotVolumeFactsV1,type HotVolumeFactsV1}from"../🟦️.ts";
import{nativeImageAttachArgumentsV1,nativeImageAttachProgramV1}from"../../../📦️artifacts/🏗️native-build/💾️storage/🍎️image/👤️owners/🟦️.ts";

const roots:string[]=[];
afterEach(()=>{for(const root of roots.splice(0))rmSync(root,{recursive:true,force:true});});
const volume=()=>{const root=mkdtempSync(join(tmpdir(),"hot-volume-"));roots.push(root);return root;};
const hooks={check:()=>{}};

test("every decision vector holds, and the Python oracle reaches the same actions",()=>{
 for(const row of fixture.cases)expect(decideHotVolumeV1(row as unknown as HotVolumeFactsV1),JSON.stringify(row)).toBe(row.action as never);
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.stderr).toBe("");expect(run.stdout).toContain(" 0 mismatches");expect(run.status).toBe(0);
});

test("on a mount of its own the marker is written once, idempotently, and the facts then say silent",async()=>{
 const mount=volume(),ports={platform:"darwin",mountOf:()=>mount};
 expect(readHotVolumeFactsV1("/x",ports).facts).toEqual({platform:"darwin",kind:"volume",marker:"absent"});
 const first=await ensureHotVolumeSilenceV1("/x",hooks,{ports,language:"en"});
 expect(first.action).toBe("silence");expect(first.line).toContain("switching its file event log off");
 expect(lstatSync(join(mount,".fseventsd","no_log")).isFile()).toBe(true);expect(existsSync(join(mount,".metadata_never_index"))).toBe(true);
 expect(readHotVolumeFactsV1("/x",ports).facts.marker).toBe("present");
 const second=await ensureHotVolumeSilenceV1("/x",hooks,{ports,language:"de"});
 expect(second.action).toBe("silent");expect(second.line).toContain("bereits abgeschaltet");
});

test("the system data volume is not touched: the line names both languages and the closed commands of a volume of its own",async()=>{
 for(const mount of HOT_VOLUME_PROTOCOL_V1.systemMounts){
  const result=await ensureHotVolumeSilenceV1("/Users/x/state",hooks,{ports:{platform:"darwin",mountOf:()=>mount},imageFolder:"/Users/x/images",seed:"/tmp/seed"});
  expect(result.action).toBe("provision");expect(result.line).toContain(" / ");expect(result.line).toContain("create -size");expect(result.line).toContain("/Users/x/images/hot.dmg");expect(result.line).toContain("/Users/x/state");expect(result.line).toContain("SEMIO_MACHINE_STATE_DIRECTORY");
 }
 const plan=hotVolumeProvisionPlanV1("/Users/x/state","/Users/x/images","/tmp/seed");
 expect(plan.create).toContain("-nospotlight");expect(plan.create).toContain("/tmp/seed");expect(plan.attach).toEqual(nativeImageAttachArgumentsV1("/Users/x/state","/Users/x/images/hot.dmg"));
});

test("other platforms and an unreadable mount do nothing to the disk",async()=>{
 const mount=volume();
 for(const platform of["linux","win32"]){const result=await ensureHotVolumeSilenceV1("/x",hooks,{ports:{platform,mountOf:()=>mount},language:"en"});expect(result.action).toBe("not-applicable");expect(existsSync(join(mount,".fseventsd"))).toBe(false);}
 const unreadable=await ensureHotVolumeSilenceV1("/x",hooks,{ports:{platform:"darwin",mountOf:()=>null},language:"en"});
 expect(unreadable.action).toBe("unknown");expect(unreadable.line).toContain("counts as logging");
});

test("the real mount of a temporary directory is read",()=>{
 const mount=mountOfDirectoryV1(tmpdir());
 if(process.platform==="win32")expect(mount).toBeNull();else{expect(typeof mount).toBe("string");expect(mount!.startsWith("/")).toBe(true);}
});
