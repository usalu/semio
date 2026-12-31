/** 🗜️ Contract: the due rule and the platform mechanism of image compaction equal an independent Python model on the language-agnostic fixture; a sweep compacts only detached, unheld sparse images that are far below their allocation. Scripted ports only
 * @see ../🧬️schema/🔣️.json */
import {expect,test,spyOn} from "bun:test";
import * as compaction from "../🟦️.ts";
import Ajv from "ajv";
import {randomUUID} from "node:crypto";
import {tmpdir} from "node:os";
import {join} from "node:path";
import recoverySchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";
import type {DiskWriterRowV1} from "../../🟦️.ts";
import {spawnSync} from "node:child_process";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {IMAGE_COMPACTION_POLICY_V1,IMAGE_COMPACTION_RULE_V1,compactSparseImagesV1,imageCompactionDueV1,imageCompactionPlanV1,type ImageCompactionPortsV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";
test("the policy and the default rule equal the schema and the fixture",()=>{expect(IMAGE_COMPACTION_POLICY_V1).toEqual(schema.policy);expect(IMAGE_COMPACTION_RULE_V1).toEqual(fixture.rule);});

test("the due rule equals the fixture and the Python model",()=>{
 const model=`import json,sys
d=json.load(sys.stdin);r=d["rule"]
def due(a,u,h):
    tight=h<r["reclaimTightHostFreeBytes"]
    floor=r["reclaimFloorBytes"]//8 if tight else r["reclaimFloorBytes"]
    return a-u>=floor and (tight or a*100>=u*r["reclaimRatioPercent"])
print(json.dumps([due(c["allocatedBytes"],c["usedBytes"],c["hostFreeBytes"]) for c in d["due"]]))
`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as boolean[];
 fixture.due.forEach((row,index)=>{expect(imageCompactionDueV1(row.allocatedBytes,row.usedBytes,row.hostFreeBytes),row.name).toBe(row.due);expect(expected[index],row.name).toBe(row.due);});
});

test("the plan of every platform equals the fixture",()=>{for(const row of fixture.plans)expect(imageCompactionPlanV1(row.platform,row.image) as Record<string,unknown>,row.image).toEqual({mechanism:row.mechanism,program:row.program,arguments:row.arguments});});

const ports=(rows:{image:string;allocatedBytes:number;usedBytes?:number}[],over:Partial<ImageCompactionPortsV1>,calls:string[]):ImageCompactionPortsV1=>({
 platform:"darwin",attached:async()=>[],holders:async()=>({kind:"free"as const}),hostFreeBytes:()=>107374182400,volumeDevice:()=>7,allocatedBytes:()=>1048576,
 candidates:async()=>rows.map(row=>({usedBytes:undefined,...row})),run:async(program,args)=>{calls.push(program+" "+args.join(" "));return true;},...over,
});
test("only detached unheld sparse images far below their allocation are compacted",async()=>{
 const calls:string[]=[],lines:string[]=[],big=8*1073741824;
 const rows=await compactSparseImagesV1("/w",ports([{image:"/w/.cache/a.sparseimage",allocatedBytes:big,usedBytes:1073741824},{image:"/w/.cache/full.sparseimage",allocatedBytes:big,usedBytes:big-1},{image:"/w/.cache/attached.sparsebundle",allocatedBytes:big},{image:"/w/.cache/held.sparseimage",allocatedBytes:big},{image:"/w/.cache/small.sparseimage",allocatedBytes:1048576},{image:"/w/.cache/fixed.dmg",allocatedBytes:big}],{attached:async()=>[{image:"/w/.cache/attached.sparsebundle",device:"/dev/disk4",mounts:[]}],holders:async paths=>paths[0]!.includes("held")?{kind:"held"as const,holders:[]}:{kind:"free"as const}},calls),{dryRun:false,language:"en",report:line=>lines.push(line)});
 expect(calls).toEqual(["hdiutil compact /w/.cache/a.sparseimage"]);
 expect(rows.map(row=>[row.image.split("/").pop(),row.result,row.reason])).toEqual([["a.sparseimage","compacted","not-due"],["attached.sparsebundle","kept","attached"],["fixed.dmg","kept","in-place"],["full.sparseimage","kept","not-due"],["held.sparseimage","kept","held"],["small.sparseimage","kept","not-due"]].map(([name,result,reason])=>[name,result,reason]));
 expect(lines.length).toBe(6);
});
test("serving graph backups never reach detached image compaction",async()=>{
 const sample=fixture.servingGraph, calls:string[]=[], rows=sample.images.map(image=>({...image,allocatedBytes:sample.allocatedBytes}));
 for(const dryRun of [false,true]){
  calls.length=0;
  const result=await compactSparseImagesV1("/w",ports(rows,{
   attached:async()=>[{image:sample.attached,device:"/dev/disk4",mounts:["/w/.cache/b/g/m"]}],
  },calls),{dryRun,language:"en"});
  const oracle=spawnSync(python,["-I","-c","import json,sys; s=json.load(sys.stdin); print(json.dumps([] if s['dryRun'] else ['hdiutil compact '+s['unrelated']]))"],{
   input:JSON.stringify({dryRun,unrelated:sample.unrelated}),encoding:"utf8",
  });
  expect(oracle.status,oracle.stderr).toBe(0);
  expect(calls).toEqual(JSON.parse(oracle.stdout));
  expect(result.filter(row=>row.image!==sample.unrelated).map(row=>[row.image,row.result,row.reason])).toEqual(sample.protected);
 }
});
test("a dry run runs nothing, an unreadable table keeps everything, a failing command is reported and cancellation stops",async()=>{
 const calls:string[]=[],row={image:"/w/.cache/a.sparseimage",allocatedBytes:8*1073741824,usedBytes:0};
 expect((await compactSparseImagesV1("/w",ports([row],{},calls),{dryRun:true,language:"en"}))[0]!.result).toBe("would-compact");expect(calls).toEqual([]);
 expect((await compactSparseImagesV1("/w",ports([row],{attached:async()=>null},calls),{dryRun:false,language:"en"}))[0]!.reason).toBe("holders-unknown");
 expect((await compactSparseImagesV1("/w",ports([row],{run:async()=>false},calls),{dryRun:false,language:"de"}))[0]!.result).toBe("failed");
 const stop=new AbortController();stop.abort();
 await expect(compactSparseImagesV1("/w",ports([row],{},calls),{dryRun:false,language:"en",signal:stop.signal})).rejects.toThrow();
});
test("pressured compaction uses the measured device and fails closed",async()=>{
 const sample=fixture.pressure,calls:string[]=[],probes:string[]=[],big=8*1073741824;
 const rows=sample.images.map(row=>({image:row.image,allocatedBytes:big,usedBytes:0}));
 const oracle=spawnSync(python,["-I","-c",`import json,sys; s=json.load(sys.stdin); print(json.dumps([r["image"] for r in s["images"] if r["device"] == s["device"] and not r["attached"] and not r["held"]]))`],{input:JSON.stringify(sample),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const make=(device:number|null,free:number|undefined)=>ports(rows,{attached:async()=>sample.images.filter(row=>row.attached).map(row=>({image:row.image,device:"/dev/disk1",mounts:[]})),holders:async paths=>sample.images.find(row=>row.image===paths[0])?.held?{kind:"held"as const,holders:[]}:{kind:"free"as const},volumeDevice:(path:string)=>{probes.push(path);return path===sample.path?device??undefined:sample.images.find(row=>row.image===path)?.device??undefined;},hostFreeBytes:(path?:string)=>{probes.push(path??"cwd");return free;}},calls);
 await compactSparseImagesV1("/w",make(sample.device,10*1073741824),{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:24*1073741824}});
 expect(calls.map(call=>call.slice("hdiutil compact ".length))).toEqual(JSON.parse(oracle.stdout));expect(probes).toContain(sample.path);expect(probes).not.toContain("cwd");
 for(const [device,free] of [[null,10*1073741824],[sample.device,undefined]] as const){calls.length=0;await compactSparseImagesV1("/w",make(device,free),{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:24*1073741824}});expect(calls).toEqual([]);}
 for(const changed of ["device","free"]){calls.length=0;let count=0;const measured=make(sample.device,1);await compactSparseImagesV1("/w",{...measured,volumeDevice:path=>path===sample.path&&changed==="device"&&++count>1?8:measured.volumeDevice(path),hostFreeBytes:path=>changed==="free"&&++count>1?undefined:measured.hostFreeBytes(path)},{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:24*1073741824}});expect(calls).toEqual([]);}
 calls.length=0;let reads=0;const same=["a","b"].map(name=>({image:"/w/.cache/"+name+".sparseimage",allocatedBytes:big,usedBytes:0}));await compactSparseImagesV1("/w",ports(same,{volumeDevice:()=>sample.device,hostFreeBytes:()=>++reads<3?1:24*1073741824},calls),{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:24*1073741824}});expect(calls).toEqual(["hdiutil compact /w/.cache/a.sparseimage"]);
 calls.length=0;reads=0;await compactSparseImagesV1("/w",ports([{image:"/w/.cache/due.sparseimage",allocatedBytes:1610612736,usedBytes:1073741824}],{volumeDevice:()=>sample.device,hostFreeBytes:()=>++reads===1?100*1073741824:1},calls),{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:200*1073741824}});expect(calls).toEqual(["hdiutil compact /w/.cache/due.sparseimage"]);
 const stop=new AbortController();stop.abort();await expect(compactSparseImagesV1("/w",make(sample.device,1),{dryRun:false,language:"en",pressure:{path:sample.path,requiredFreeBytes:24*1073741824},signal:stop.signal})).rejects.toThrow();
});
test("a partition without an authored rule reclaims by the default rule",async()=>{
 const{repositoryPartitionReclaimRuleV1}=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts");
 for(const partition of["tools","products","graph","diagnostics","rust"] as const)expect(repositoryPartitionReclaimRuleV1(partition),partition).toEqual(fixture.rule);
});

test("the declared compaction writer binds to the real cancellable owner",async()=>{
 const declared=recoverySchema.definitions.Writers.const.find(row=>row.id==="image-compaction") as DiskWriterRowV1|undefined;
 expect(declared).toBeDefined();
 expect(new Ajv({strict:false}).validate(recoverySchema.definitions.Writer,declared)).toBe(true);
 const workspace=join(tmpdir(),"semio-compaction-"+randomUUID());
 const [writer]=realDiskWritersV1({workspace,home:workspace,tmp:workspace,uid:0,environment:{},dryRun:true},[declared!]);
 expect(writer!.row).toEqual(declared!);
 expect(writer!.root).toBe(join(workspace,".cache"));
 expect(await writer!.measure()).toBe(0);
 expect(typeof writer!.collect).toBe("function");
 const stop=new AbortController();stop.abort();
 await expect(writer!.collect!({needBytes:1,signal:stop.signal})).rejects.toThrow();
});

test("the foreground writer forwards the measured pressure path",async()=>{
 const declared=recoverySchema.definitions.Writers.const.find(row=>row.id==="image-compaction") as DiskWriterRowV1,workspace=join(tmpdir(),"semio-pressure-"+randomUUID()),seen:unknown[]=[];
 const run=spyOn(compaction,"compactSparseImagesV1").mockImplementation(async(_root,_ports,options)=>{seen.push(options.pressure);return [];});
 try{const [writer]=realDiskWritersV1({workspace,home:workspace,tmp:workspace,uid:0,environment:{},pressure:{path:"/pressured",requiredFreeBytes:100}},[declared!]);await writer!.collect!({needBytes:1});expect(seen).toEqual([{path:"/pressured",requiredFreeBytes:100}]);}finally{run.mockRestore();}
});
