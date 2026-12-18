import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import{partitionGroupV1,partitionDigestVariableV1,partitionGroupDigestV1,partitionRootVariableV1}from"../../🔀️partition/📌️retention/🟦️.ts";
import{partitionEntryKeysV1,pinnedCommandEnvironmentV1,resolvePartitionPinV1,type PartitionPinPortsV1}from"../🟦️.ts";
import{pinScopePolicyV1}from"../../🪪️pin-scope/🟦️.ts";
import fixture from"./🔣️.json"with{type:"json"};

const pointer=(entry:string,digit:string)=>({version:1 as const,entry,digest:digit.repeat(64),loader:"f".repeat(64),bytes:1,files:1,promotedAtMs:1,previous:[]}),group=partitionGroupV1(pointer("door","a"),[pointer("kernel","b")]);
const ports=(answers:{read:boolean;repin:boolean;establish:boolean}):PartitionPinPortsV1=>({read:()=>answers.read?group:undefined,repin:()=>answers.repin?{token:"restored",group}:undefined,establish:()=>answers.establish?{token:"established",group}:undefined});

test("the pin of a command comes from the inherited token, the inherited digest or its own start, never from a moving pointer",()=>{
 for(const row of fixture.cases){
  const environment={...row.environment.token?{SEMIO_SEALED_PARTITION_PIN:"inherited"}:{},...row.environment.digest?{[partitionDigestVariableV1]:"d"}:{}},resolution=resolvePartitionPinV1(environment,ports(row.ports)),expected=row.expected as{route?:string;lease?:boolean;refusal?:string};
  expect<unknown>("refusal"in resolution?{refusal:resolution.refusal}:{route:resolution.route,lease:resolution.lease!==undefined},row.name).toEqual(expected);
 }
});
test("a pin the process established names its group and door for the kernel, a restored one only replaces the token, an inherited one changes nothing",()=>{
 const base={SEMIO_SEALED_PARTITION_PIN:"old",KEEP:"1"},owner={[pinScopePolicyV1.owner]:expect.stringMatching(/^[1-9]\d*:[1-9]\d*$/u)};
 expect(pinnedCommandEnvironmentV1(base,{route:"inherited",group},"/r")).toBe(base);
 expect(pinnedCommandEnvironmentV1(base,{route:"inherited",group,lease:"mine"},"/r")).toEqual({SEMIO_SEALED_PARTITION_PIN:"mine",[partitionRootVariableV1]:"/r",KEEP:"1",...owner});
 expect(pinnedCommandEnvironmentV1(base,{route:"restored",group,lease:"new"},"/r")).toEqual({SEMIO_SEALED_PARTITION_PIN:"new",[partitionRootVariableV1]:"/r",KEEP:"1",...owner});
 expect(pinnedCommandEnvironmentV1({KEEP:"1"},{route:"established",group,lease:"own"},"/r")).toEqual({KEEP:"1",SEMIO_SEALED_PARTITION_PIN:"own",[partitionRootVariableV1]:"/r",[partitionDigestVariableV1]:partitionGroupDigestV1(group),SEMIO_SEALED_DOOR_DIGEST:"a".repeat(64),...owner});
});
test("an independent Python model of the decision agrees with every vector",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toContain(`${fixture.cases.length} cases agree`);
 expect(run.status).toBe(0);
});
test("the entries a command pins and looks up are keyed below the repository root that owns the code, never below its workspace or working directory (a source snapshot is another tree)",()=>{
 const keys=partitionEntryKeysV1(),all=[keys.door,...keys.kernels],cwd=process.cwd();
 expect(all.every(key=>!key.startsWith("..")&&!key.startsWith("/")&&!key.includes("\\")),all.join(" ")).toBe(true);
 expect(keys.door.endsWith("/🚪️entry/🟦️.ts")).toBe(true);expect(keys.kernels.some(key=>key.endsWith("/🧰️utility/🟦️.ts"))).toBe(true);
 try{process.chdir(tmpdir());expect(partitionEntryKeysV1()).toEqual(keys);}finally{process.chdir(cwd);}
});
