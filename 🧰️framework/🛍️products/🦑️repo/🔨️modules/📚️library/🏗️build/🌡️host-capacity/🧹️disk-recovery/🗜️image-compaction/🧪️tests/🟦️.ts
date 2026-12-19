/** 🗜️ Contract: the due rule and the platform mechanism of image compaction equal an independent Python model on the language-agnostic fixture; a sweep compacts only detached, unheld sparse images that are far below their allocation. Scripted ports only
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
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

test("the plan of every platform equals the fixture",()=>{for(const row of fixture.plans)expect(imageCompactionPlanV1(row.platform,row.image),row.image).toEqual({mechanism:row.mechanism,program:row.program,arguments:row.arguments});});

const ports=(rows:{image:string;allocatedBytes:number;usedBytes?:number}[],over:Partial<ImageCompactionPortsV1>,calls:string[]):ImageCompactionPortsV1=>({
 platform:"darwin",attached:async()=>[],holders:async()=>0,hostFreeBytes:()=>107374182400,allocatedBytes:()=>1048576,
 candidates:async()=>rows.map(row=>({usedBytes:undefined,...row})),run:async(program,args)=>{calls.push(program+" "+args.join(" "));return true;},...over,
});
test("only detached unheld sparse images far below their allocation are compacted",async()=>{
 const calls:string[]=[],lines:string[]=[],big=8*1073741824;
 const rows=await compactSparseImagesV1("/w",ports([{image:"/w/.cache/a.sparseimage",allocatedBytes:big,usedBytes:1073741824},{image:"/w/.cache/full.sparseimage",allocatedBytes:big,usedBytes:big-1},{image:"/w/.cache/attached.sparsebundle",allocatedBytes:big},{image:"/w/.cache/held.sparseimage",allocatedBytes:big},{image:"/w/.cache/small.sparseimage",allocatedBytes:1048576},{image:"/w/.cache/fixed.dmg",allocatedBytes:big}],{attached:async()=>[{image:"/w/.cache/attached.sparsebundle",device:"/dev/disk4",mounts:[]}],holders:async paths=>paths[0]!.includes("held")?1:0},calls),{dryRun:false,language:"en",report:line=>lines.push(line)});
 expect(calls).toEqual(["hdiutil compact /w/.cache/a.sparseimage"]);
 expect(rows.map(row=>[row.image.split("/").pop(),row.result,row.reason])).toEqual([["a.sparseimage","compacted","not-due"],["attached.sparsebundle","kept","attached"],["fixed.dmg","kept","in-place"],["full.sparseimage","kept","not-due"],["held.sparseimage","kept","held"],["small.sparseimage","kept","not-due"]].map(([name,result,reason])=>[name,result,reason]));
 expect(lines.length).toBe(6);
});
test("a dry run runs nothing, an unreadable table keeps everything, a failing command is reported and cancellation stops",async()=>{
 const calls:string[]=[],row={image:"/w/.cache/a.sparseimage",allocatedBytes:8*1073741824,usedBytes:0};
 expect((await compactSparseImagesV1("/w",ports([row],{},calls),{dryRun:true,language:"en"}))[0]!.result).toBe("would-compact");expect(calls).toEqual([]);
 expect((await compactSparseImagesV1("/w",ports([row],{attached:async()=>null},calls),{dryRun:false,language:"en"}))[0]!.reason).toBe("holders-unknown");
 expect((await compactSparseImagesV1("/w",ports([row],{run:async()=>false},calls),{dryRun:false,language:"de"}))[0]!.result).toBe("failed");
 const stop=new AbortController();stop.abort();
 await expect(compactSparseImagesV1("/w",ports([row],{},calls),{dryRun:false,language:"en",signal:stop.signal})).rejects.toThrow();
});
test("a partition without an authored rule reclaims by the default rule",async()=>{
 const{repositoryPartitionReclaimRuleV1}=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/♻️reclaim/🟦️.ts");
 for(const partition of["tools","products","graph","diagnostics","rust"] as const)expect(repositoryPartitionReclaimRuleV1(partition),partition).toEqual(fixture.rule);
});
