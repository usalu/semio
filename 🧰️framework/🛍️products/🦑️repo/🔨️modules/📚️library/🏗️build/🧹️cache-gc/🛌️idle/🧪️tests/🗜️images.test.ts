/** 🗜️ Contract: compaction over fixed images in scratch directories returns the blocks of a due image once, leaves a leased or busy one attached and finds every generation of the compiler parent; an independent Python model names the same images. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,truncateSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {acquireResourceLease,type ResourceLeaseControl} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import type {NativeImageReclaimPortV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {compactOnIdleV1,planIdleCompactionV1} from "../🟦️.ts";
import {IMAGE_COMPACTION_RULE_V1} from "../../../🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🟦️.ts";
import {CACHE_GC_LIMITS_V1} from "../../🧬️schema/🟦️.ts";
import {nativeImageReclaimDueV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import {repositoryCacheBudgetV1} from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import {compactableImageDirectoriesV1,compactRepositoryImagesV1,imageCompactionPortsV1,type ImageCompactionMachineV1} from "../🔌️real/🟦️.ts";

const sandbox=realpathSync(mkdtempSync(join(tmpdir(),"idle-images-")));
afterAll(()=>{rmSync(sandbox,{recursive:true,force:true});});
const image=(name:string,content=2*1024*1024):string=>{const directory=join(sandbox,name);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"fixed.dmg"),Buffer.alloc(content,1));return directory;};

test("the partitions with an image and every generation of the compiler parent are named, nothing else",()=>{
 const declared=[image("b/t"),join(sandbox,"b/d")],parent=image("x/p"),other=image("x/p-16c1dec9");
 image("x/pq");image("x/p-old.bak");mkdirSync(declared[1]!,{recursive:true});
 const named=compactableImageDirectoriesV1(declared,parent,"fixed.dmg");
 const oracle=spawnSync(testPythonV1()??"python3",["-I","-c",`import json,os,re,sys
v=json.load(sys.stdin)
stem=os.path.basename(v["parent"]);top=os.path.dirname(v["parent"])
beside=[os.path.join(top,n) for n in os.listdir(top) if re.fullmatch(re.escape(stem)+"(-[0-9a-f]+)?",n)]
print(json.dumps(sorted(d for d in set(v["declared"]+beside) if os.path.isfile(os.path.join(d,"fixed.dmg")))))`],{input:JSON.stringify({declared,parent}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 expect([...named]).toEqual(JSON.parse(oracle.stdout));
 expect([...named]).toEqual([declared[0]!,parent,other].sort());
});

test("a due image is reclaimed once, a leased one and one with open files stay, a full one is not due",async()=>{
 const leaseDirectory=join(sandbox,"leases"),directories=["free","leased","open","full"].map(name=>image("run/"+name)),[free,leased,open,full]=directories as [string,string,string,string];
 const control:ResourceLeaseControl={signal:new AbortController().signal,remainingMilliseconds:()=>60_000,publish:()=>{},yieldContinuation:async()=>{}} as unknown as ResourceLeaseControl,touched:string[]=[],asked:string[]=[];
 const port=(directory:string,path:string):NativeImageReclaimPortV1=>({
  attachedDevice:async()=>null,
  detach:async()=>{},
  attach:async()=>{touched.push(directory);if(directory===open)throw new Error("hdiutil: detach failed - Resource busy");},
  allocatedBytes:()=>existsSync(path)?1:0,
  dispose:()=>{},
  trim:async()=>{truncateSync(path,0);},
 });
 const gigabyte=1024**3,machine:ImageCompactionMachineV1={imageName:"fixed.dmg",leaseDirectory,stamps:join(sandbox,"stamps.json"),control,port,hostFreeBytes:()=>100*gigabyte,usedBytes:directory=>directory===full?0:undefined,returnOnline:async directory=>{asked.push(directory);return directory===leased?{outcome:"returned",beforeBytes:2,afterBytes:1}:{outcome:"refused",reason:"kick-backoff"};}};
 const ports=imageCompactionPortsV1({...machine,usedBytes:directory=>directory===full?100*gigabyte:undefined});
 const sized=Object.freeze({...ports,due:(directory:string)=>directory===full?ports.due(directory):true});
 const held=await acquireResourceLease({directory:leaseDirectory,resource:"native-fixed-image:"+leased,mode:"shared",signal:control.signal,control,timeoutMs:0});
 const pass=()=>compactOnIdleV1({partitions:directories,ports:sized,minimumIntervalMilliseconds:3600000,maximumMilliseconds:60000});
 try{expect((await pass()).map(row=>row.result)).toEqual(["compacted","returned","busy","not-due"]);}finally{held.release();}
 expect(touched).not.toContain(leased);
 expect(asked).toEqual([leased,open]);
 expect(ports.lastAt(leased)).toBeUndefined();
 expect((await pass()).map(row=>row.result)).toEqual(["too-soon","compacted","busy","not-due"]);
},60_000);

test("the dry run over a repository without images composes the real budget and names nothing",async()=>{
 const workspace=join(sandbox,"repository"),lines:string[]=[],signal=new AbortController().signal;mkdirSync(workspace,{recursive:true});
 await compactRepositoryImagesV1({workspace,control:{signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as unknown as ResourceLeaseControl,dryRun:true,write:line=>{lines.push(line);}});
 expect(lines).toEqual([]);
},60_000);

test("the planner runs on the declared budget, rule and limits, so a removed field turns this red",async()=>{
 const gigabyte=1024**3;
 expect(nativeImageReclaimDueV1(IMAGE_COMPACTION_RULE_V1,64*gigabyte,gigabyte,100*gigabyte)).toBe(true);
 expect(planIdleCompactionV1([{partition:"a",due:true,lastAt:1000}],1001,CACHE_GC_LIMITS_V1.idleCompactionIntervalMilliseconds)[0]!.verdict).toBe("too-soon");
 expect(CACHE_GC_LIMITS_V1.idleCompactionMaximumMilliseconds).toBeGreaterThan(0);
 if(process.platform!=="darwin")return;
 const workspace=join(sandbox,"declared"),lines:string[]=[],signal=new AbortController().signal;mkdirSync(workspace,{recursive:true});
 const directory=repositoryCacheBudgetV1(workspace).partitions.dependencies.directory;mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"fixed.dmg"),"not an image");
 await compactRepositoryImagesV1({workspace,control:{signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}} as unknown as ResourceLeaseControl,dryRun:true,write:line=>{lines.push(line);}});
 expect(lines).toEqual([`Image ${directory}: not-due / Abbild ${directory}: nicht fällig`]);
},60_000);
