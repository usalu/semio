import type {DarwinHostCommitmentV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import{createIssuedResourceControlV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {afterAll,beforeAll,expect,test} from "bun:test";
import {pinHostFreeBytesForSizingV1,pinVolumeBytesForSizingV1} from "../📐️elastic/🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import authoredPolicy from "../🔣️policy.json";
import platformProjection from "./🧫️fixtures/platform-projection.json";
import fixture from "./🧫️fixtures/🔣️.json";
import {pinnedPartitionCapacityV1} from "../📌️receipt/🟦️.ts";
import {essentialRepositoryCachePartitionsV1,readRepositoryCacheBudgetV1,repositoryCacheBudgetV1,repositoryPartitionBaseDirectoryV1} from "../🟦️.ts";
import {repositoryShortRootV1} from "../📂️paths/🏠️short-root.ts";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {repositoryStrictStorageV1} from "../../🟦️.ts";
import {cleanProtectedPrefixes,cleanRemovalProtection} from "../../../../../🧼️workspace-cleanup/🛡️protection/🟦️.ts";
import {cleanRemovePath} from "../../../../../🧼️workspace-cleanup/🗑️removal/🟦️.ts";
import {dirname,resolve,join} from "node:path";
import {withRepositoryCacheStoreV1} from "../📥️opening/🏪️store/🟦️.ts";
import {openRepositoryCachePartitionAttemptV1} from "../📥️opening/🟦️.ts";
import {runProbe} from "../../../../../🏃️process/🔍️probe/🟦️.ts";
import {withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {existsSync,lstatSync,readdirSync,readFileSync} from "node:fs";
import{privateRepositoryWorkspaceV1}from"../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {declareLibraryBuildTestEnvelopeV1} from "../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"storage-budget"});
const repository=await privateRepositoryWorkspaceV1();
const {darwinCompilerParent,...corePartitions}=authoredPolicy.partitions;
const policy={...authoredPolicy,partitions:corePartitions};

test("compiler parent projection agrees with the shared platform matrix and SQLite",()=>{
 const database=new Database(":memory:");
 try{
  const encoded=JSON.stringify(authoredPolicy.partitions);
  for(const row of platformProjection){
   const platform=row.platform==="macos"?"darwin":row.platform==="windows"?"win32":"linux";
   const actual=readRepositoryCacheBudgetV1(authoredPolicy,platform);
   const oracle=database.query("SELECT count(*) partitions,sum(json_extract(value,'$.capacityBytes')) bytes FROM json_each(?1) WHERE key<>'darwinCompilerParent' OR ?2").get(encoded,Number(row.includesParent)) as {partitions:number;bytes:number};
   expect(Object.keys(actual.partitions).length).toBe(row.partitionCount);
   expect(oracle.partitions).toBe(row.partitionCount);
   expect(actual.partitionBytes).toBe(oracle.bytes);
   expect(actual.partitionBytes-fixture.expectedPartitionBytes).toBe(row.extraBytes);
   expect(actual.partitions.darwinCompilerParent?.capacityBytes).toBe(row.includesParent?darwinCompilerParent.capacityBytes:undefined);
  }
  expect(darwinCompilerParent.directory.startsWith(".cache/")).toBe(false);
  expect(darwinCompilerParent.placement).toBe("short-root");
  expect(readRepositoryCacheBudgetV1(authoredPolicy,"darwin").headroomBytes).toBeGreaterThanOrEqual(0);
 }finally{database.close();}
});


test("generic cleanup protects the dedicated compiler parent and funded sibling",()=>{
 const parent=repositoryCacheBudgetV1(repository.root).partitions.darwinCompilerParent;
 if(process.platform!=="darwin"){expect(parent).toBeUndefined();return;}
 expect(parent).toBeDefined();
 const fence=dirname(parent!.directory),child=parent!.directory+"-"+"ab".repeat(8);
 const view={kind:()=>"missing" as const,children:()=>[],read:()=>undefined};
 expect(cleanProtectedPrefixes(repository.root)).toContain(fence);
 for(const target of [parent!.directory,child,join(child,"fixed.dmg"),join(child,"m","r")]){
  expect(cleanRemovalProtection(repository.root,target,view)).toContain(target);
 }
});

test("generic partition opener cannot birth the Darwin compiler parent without host funding",async()=>{
 if(process.platform!=="darwin")return;
 const directory=repositoryPartitionBaseDirectoryV1(repository.root,"darwinCompilerParent");
 expect(directory).toBe(join(repositoryShortRootV1(repository.root),"x","p"));
 expect(directory.startsWith(repository.root)).toBe(false);
 expect(existsSync(directory)).toBe(false);
 await withBuildTestInvocationV1(async original=>{
  const control=createIssuedResourceControlV1(original,"cache:store-entry",0);
  const run=openRepositoryCachePartitionAttemptV1(repository.root,"darwinCompilerParent",control,async()=>{throw Error("Unfunded lease opener ran");});
  await expect(run).rejects.toThrow("requires a host-funded setup scope");
  const forged=openRepositoryCachePartitionAttemptV1(repository.root,"darwinCompilerParent",control,async()=>{throw Error("Forged lease opener ran");},Object.freeze({}) as DarwinHostCommitmentV1);
  await expect(forged).rejects.toThrow("Original scoped Darwin host commitment required");
 });
 expect(existsSync(directory)).toBe(false);
});

/** 🎚️ Keeps authored logical observation limits independent of every physical capacity charge. */
test("closed repository publication logical observation policy leaves the physical ledger unchanged",()=>{
 const database=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema),cases=new Ajv({strict:true}).compile(schema.$defs.logicalCase);try{expect((policy.partitions.tools as any).maximumLogicalBytes).toBe(policy.partitions.tools.capacityBytes-1048576);const physical=Object.fromEntries(Object.entries(policy.partitions).map(([id,row])=>[id,row.capacityBytes]));for(const row of fixture.logicalCases){expect(cases(row),row.id).toBe(true);const value:any=structuredClone(policy);if(row.missing)delete value.partitions.tools.maximumLogicalBytes;else value.partitions.tools.maximumLogicalBytes=row.maximumLogicalBytes;const encoded=JSON.stringify(value),oracle=database.query("SELECT json_type(?1,'$.partitions.tools.maximumLogicalBytes') IN('integer','real') AND json_extract(?1,'$.partitions.tools.maximumLogicalBytes')=CAST(json_extract(?1,'$.partitions.tools.maximumLogicalBytes') AS INTEGER) AND json_extract(?1,'$.partitions.tools.maximumLogicalBytes') BETWEEN 1 AND 103080263680 accepted,(SELECT sum(json_extract(value,'$.capacityBytes')) FROM json_each(?1,'$.partitions')) bytes").get(encoded)as{accepted:number|null;bytes:number};expect(validate(value),row.id).toBe(row.accepted);expect(Boolean(oracle.accepted),row.id).toBe(row.accepted);expect(oracle.bytes).toBe(fixture.expectedPartitionBytes);if(row.accepted){const actual:any=readRepositoryCacheBudgetV1(value);expect(actual.partitionBytes).toBe(fixture.expectedPartitionBytes);expect(actual.headroomBytes).toBe(fixture.expectedHeadroomBytes);expect(actual.partitions.tools.maximumLogicalBytes).toBe(row.maximumLogicalBytes);expect(Object.fromEntries(Object.entries(actual.partitions).map(([id,part]:[string,any])=>[id,part.capacityBytes]))).toEqual(physical);}else expect(()=>readRepositoryCacheBudgetV1(value)).toThrow();}expect(physical.tools).toBe(8589934592);expect((policy.partitions.tools as any).maximumLogicalBytes).toBeLessThanOrEqual(physical.tools!-1048576);}finally{database.close();}
});

test("closed repository cache partitions agree with independent SQLite byte and path admission",()=>{
 const database=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema);
 try{for(const row of fixture.cases){
  const value=structuredClone(policy);if(row.mutation==="oversubscribed")value.partitions.products.capacityBytes=value.maximumBytes;if(row.mutation==="overlapping")value.partitions.tools.directory=value.partitions.rust.directory+"/nested";if(row.mutation==="escaping")value.partitions.tools.directory="../foreign";if(row.mutation==="unaligned")value.partitions.tools.capacityBytes++;if(row.mutation==="missing")delete (value.partitions as any).tools;if(row.mutation==="control-overlap")value.partitions.tools.directory=".cache/b/c/t";
  const encoded=JSON.stringify(value),sum=(database.query("SELECT sum(json_extract(value,'$.capacityBytes')) AS bytes FROM json_each(?,'$.partitions')").get(encoded) as {bytes:number}).bytes;
  const unsafe=(database.query("SELECT count(*) AS count FROM json_each(?,'$.partitions') WHERE json_extract(value,'$.directory') LIKE '%..%' OR json_extract(value,'$.capacityBytes') % 1048576 != 0 OR instr(json_extract(value,'$.directory') || '/', '.cache/b/c/') = 1 OR instr('.cache/b/c/',json_extract(value,'$.directory') || '/') = 1").get(encoded) as {count:number}).count;
  const overlaps=(database.query("SELECT count(*) AS count FROM json_each(?,'$.partitions') a JOIN json_each(?,'$.partitions') b ON a.key < b.key WHERE json_extract(a.value,'$.directory') = json_extract(b.value,'$.directory') OR instr(json_extract(a.value,'$.directory') || '/',json_extract(b.value,'$.directory') || '/') = 1 OR instr(json_extract(b.value,'$.directory') || '/',json_extract(a.value,'$.directory') || '/') = 1").get(encoded,encoded) as {count:number}).count;
  const oracle=validate(value)&&sum+value.maximumControlBytes<=value.maximumBytes&&unsafe===0&&overlaps===0;
  expect(oracle,row.id).toBe(row.accepted);if(row.accepted){const actual:any=readRepositoryCacheBudgetV1(value);expect(actual.partitionBytes).toBe(sum);expect(sum).toBe(fixture.expectedPartitionBytes);expect(actual.headroomBytes).toBe(fixture.expectedHeadroomBytes);}else expect(()=>readRepositoryCacheBudgetV1(value),row.id).toThrow();
 }}finally{database.close();}
});

test("owned process probe captures exact bytes inside actual fixed diagnostics storage",async()=>{
 await withBuildTestInvocationV1(async original=>withRepositoryCacheStoreV1(repository.root,"diagnostics",original,createIssuedResourceControlV1(original,"cache:store-entry",0),async store=>{
  const names=["SEMIO_DIAGNOSTIC_DIRECTORY"] as const,previous=Object.fromEntries(names.map(name=>[name,process.env[name]])),directory=store.environment.SEMIO_DIAGNOSTIC_DIRECTORY!;for(const name of names)process.env[name]=directory;
  const database=new Database(":memory:");try{const before=readdirSync(directory).sort(),script='process.stdout.write(Buffer.from(process.argv[1],"base64"));process.stderr.write(Buffer.from(process.argv[2],"base64"));',result=runProbe("node",["-e",script,Buffer.from(fixture.probe.stdout).toString("base64"),Buffer.from(fixture.probe.stderr).toString("base64")],{cwd:process.cwd(),env:store.environment,budgetMs:5000}),oracle=database.query("SELECT length(cast(? AS blob)) AS bytes").get(fixture.probe.stdout) as {bytes:number};expect(result.stdout).toBe(fixture.probe.stdout);expect(result.stderr).toBe(fixture.probe.stderr);expect(result.status).toBe(fixture.probe.status);expect(Buffer.byteLength(result.stdout)).toBe(oracle.bytes);expect(readdirSync(directory).sort()).toEqual(before);expect(lstatSync(store.image.image).blocks*512).toBeLessThanOrEqual(store.image.maximumPhysicalBytes);await store.recheck();}finally{database.close();for(const name of names)if(previous[name]===undefined)delete process.env[name];else process.env[name]=previous[name];}
 }));
},120000);

/** 🧊️ Keeps the Nx graph pool a top-level image whose charge leaves room for funded namespace children. */
test("the nx cache is a declared top-level partition with a funded namespace envelope",()=>{
 const database=new Database(":memory:");
 try{const row=fixture.nxPartition,declared=policy.partitions.nx as Record<string,unknown>,actual=readRepositoryCacheBudgetV1(policy).partitions;expect(declared).toEqual(row.declaration);
  const oracle=database.query("SELECT json_extract(?1,'$.nx.directory') directory,(SELECT count(*) FROM json_each(?1) p WHERE p.key<>'nx' AND (instr(json_extract(p.value,'$.directory')||'/',json_extract(?1,'$.nx.directory')||'/')=1 OR instr(json_extract(?1,'$.nx.directory')||'/',json_extract(p.value,'$.directory')||'/')=1)) overlaps,(json_extract(?1,'$.nx.capacityBytes')-1048576-json_extract(?1,'$.nx.maximumArtifactBytes'))/(?2+?3) children").get(JSON.stringify(policy.partitions),row.childPhysicalBytes,row.childMetadataBytes)as{directory:string;overlaps:number;children:number};
  expect(oracle.directory).toBe(".cache/b/n");expect(oracle.overlaps).toBe(0);expect(oracle.children).toBeGreaterThanOrEqual(row.minimumChildren);expect(actual.nx.maximumArtifactBytes).toBe(row.declaration.maximumArtifactBytes);
  for(const[id,partition]of Object.entries(actual))if(id!=="nx"&&id!=="state")expect(partition.maximumArtifactBytes,id).toBe(partition.filesystemBytes);
 }finally{database.close();}
});

test("ordinary cleanup cannot retire the authored fixed cache backings",()=>{
 const database=new Database(":memory:"),root=repository.root,protectedPaths=cleanProtectedPrefixes(root),view={kind:()=>"missing" as const,children:()=>[],read:()=>undefined};
 try{for(const row of Object.values(policy.partitions)){const path=resolve(root,row.directory),oracle=database.query("SELECT ? || '/' || ? AS path").get(root,row.directory) as {path:string};expect(path).toBe(oracle.path);expect(protectedPaths).toContain(path);for(const candidate of fixture.cleanupSuffixes.map(suffix=>suffix?join(path,suffix):path)){expect(cleanRemovalProtection(root,candidate,view)).toContain(candidate);for(const incremental of [false,true])expect(cleanRemovePath(root,candidate,true,[],false,incremental)).toBe(false);}}for(const relative of [...fixture.protectedAncestors,fixture.bootstrapControlDirectory]){const path=resolve(root,relative);expect(cleanRemovalProtection(root,path,view)).toContain(path);expect(cleanRemovePath(root,path,true,[],true,true)).toBe(false);}}finally{database.close();}
});

/** 🪫️ Keeps the logical limit of the tiny lease partition inside the bytes its filesystem can hold. */
test("tiny cache partitions bound their logical limit by the filesystem bytes",()=>{
 const actual=readRepositoryCacheBudgetV1(policy).partitions,leases=actual.leases;
 expect(leases.maximumLogicalBytes).toBeLessThanOrEqual(leases.filesystemBytes);
 const value:any=structuredClone(policy);value.partitions.leases.maximumLogicalBytes=leases.filesystemBytes+1;
 expect(()=>readRepositoryCacheBudgetV1(value)).toThrow("Tiny cache partition");
 value.partitions.leases.maximumLogicalBytes=leases.filesystemBytes;expect(()=>readRepositoryCacheBudgetV1(value)).not.toThrow();
});

/** 🏞️ Sizes against a host with room for every declared share, so the declared capacity is what a born receipt or the policy answers whatever the free bytes of the machine running the test. */
const pinAmpleHostV1=():void=>{pinHostFreeBytesForSizingV1(2**50);pinVolumeBytesForSizingV1(2**51);};
beforeAll(pinAmpleHostV1);
afterAll(()=>{pinHostFreeBytesForSizingV1(undefined);pinVolumeBytesForSizingV1(undefined);});

test("a policy target changed after birth leaves an existing partition at its own size until the explicit reset births a new one, and agrees with an independent Python model",()=>{
 const declared=policy.partitions.dependencies,unit=1048576,rows=[
  {id:"born-smaller",receipt:{maximumPhysicalBytes:8*2**30},expected:8*2**30},
  {id:"born-equal",receipt:{maximumPhysicalBytes:declared.capacityBytes},expected:declared.capacityBytes},
  {id:"born-larger-than-declared",receipt:{maximumPhysicalBytes:declared.capacityBytes+unit},expected:declared.capacityBytes+unit},
  {id:"unaligned",receipt:{maximumPhysicalBytes:8*2**30+1},expected:declared.capacityBytes},
  {id:"below-minimum",receipt:{maximumPhysicalBytes:unit},expected:declared.capacityBytes},
  {id:"not-a-number",receipt:{maximumPhysicalBytes:"8589934592"},expected:declared.capacityBytes},
  {id:"no-receipt",receipt:null,expected:declared.capacityBytes},
  {id:"unreadable",receipt:"{",expected:declared.capacityBytes}
 ],model=`import json,sys
d,rows=json.loads(sys.argv[1]),json.loads(sys.argv[2])
out={}
for r in rows:
    v=r["bytes"]
    ok=isinstance(v,int) and not isinstance(v,bool) and v%1048576==0 and v>=33554432
    out[r["id"]]=v if ok else d
print(json.dumps(out))`,run=Bun.spawnSync(["python3","-I","-c",model,JSON.stringify(declared.capacityBytes),JSON.stringify(rows.map(row=>({id:row.id,bytes:row.receipt&&typeof row.receipt==="object"?row.receipt.maximumPhysicalBytes:null})))]);
 expect(run.exitCode,run.stderr.toString()).toBe(0);const independent=JSON.parse(run.stdout.toString());
 const pinRust=(root:string)=>{mkdirSync(join(root,".cache","b"),{recursive:true});const rustDirectory=join(root,policy.partitions.rust.directory);mkdirSync(rustDirectory,{recursive:true});writeFileSync(join(rustDirectory,"image.json"),JSON.stringify({maximumPhysicalBytes:policy.partitions.rust.capacityBytes}));},control=mkdtempSync(join(tmpdir(),"budget-pin-")),base=(()=>{try{pinRust(control);return repositoryCacheBudgetV1(control);}finally{rmSync(control,{recursive:true,force:true});}})();
 for(const row of rows){
  const root=mkdtempSync(join(tmpdir(),"budget-pin-"));
  try{
   pinRust(root);const directory=join(root,declared.directory);mkdirSync(directory,{recursive:true});
   if(row.receipt!==null)writeFileSync(join(directory,"image.json"),typeof row.receipt==="string"?row.receipt:JSON.stringify(row.receipt));
   expect(pinnedPartitionCapacityV1(directory,declared.capacityBytes),row.id).toBe(row.expected);expect(independent[row.id],row.id).toBe(row.expected);
   const budget=repositoryCacheBudgetV1(root),partition=budget.partitions.dependencies;
   expect(partition.capacityBytes,row.id).toBe(row.expected);expect(partition.filesystemBytes,row.id).toBe(row.expected-unit);
   expect(budget.partitionBytes-base.partitionBytes,row.id).toBe(row.expected-base.partitions.dependencies.capacityBytes);
   expect(budget.maximumBytes-base.maximumBytes,row.id).toBe(row.expected-base.partitions.dependencies.capacityBytes);
   expect(budget.headroomBytes,row.id).toBe(base.headroomBytes);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

/** 🏔️ An image published above the image cap (born before the cap, 36 GiB dependencies and 96 GiB rust here) stays openable: the resolved budget carries its exact receipt envelope for the receiver, while the declared policy stays within the cap. */
test("a partition published above its declared capacity keeps its exact envelope in the resolved budget",()=>{
 const root=mkdtempSync(join(tmpdir(),"budget-oversize-")),GiB=2**30,unit=1048576,write=(id:"rust"|"dependencies",bytes:number)=>{const directory=join(root,policy.partitions[id].directory);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:bytes}));};
 try{
  mkdirSync(join(root,".cache","b"),{recursive:true});write("rust",96*GiB);write("dependencies",36*GiB);
  const budget=repositoryCacheBudgetV1(root),strict=repositoryStrictStorageV1(root);
  expect(budget.partitions.dependencies.capacityBytes).toBe(36*GiB);expect(budget.partitions.dependencies.filesystemBytes).toBe(36*GiB-unit);
  expect(budget.partitions.rust.capacityBytes).toBe(96*GiB);expect(strict.capacityBytes).toBe(96*GiB);expect(strict.filesystemBytes).toBe(96*GiB-unit);
  expect(()=>readRepositoryCacheBudgetV1({...structuredClone(policy),partitions:{...policy.partitions,dependencies:{...policy.partitions.dependencies,capacityBytes:36*GiB}}})).not.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("opposing pinned capacities survive when the repository maximum is unchanged",()=>{
 const root=mkdtempSync(join(tmpdir(),"budget-opposing-")),step=2**30,database=new Database(":memory:");
 try{
  const deltas={tools:step,products:-step};
  for(const id of ["rust","tools","products"] as const){
   const part=policy.partitions[id],path=join(root,part.directory);
   mkdirSync(path,{recursive:true});
   const delta=id==="rust"?0:deltas[id];
   writeFileSync(join(path,"image.json"),JSON.stringify({maximumPhysicalBytes:part.capacityBytes+delta}));
  }
  const budget=repositoryCacheBudgetV1(root),oracle=database.query("SELECT sum(value) AS delta FROM json_each(?)").get(JSON.stringify(deltas)) as {delta:number};
  expect(budget.maximumBytes).toBe(policy.maximumBytes+oracle.delta);
  expect(budget.partitions.tools.capacityBytes).toBe(policy.partitions.tools.capacityBytes+deltas.tools);
  expect(budget.partitions.products.capacityBytes).toBe(policy.partitions.products.capacityBytes+deltas.products);
 }finally{database.close();rmSync(root,{recursive:true,force:true});}
});

test("a tiny foreign receipt of one partition is ignored for that partition and never breaks the budget of the repository",()=>{
 const root=mkdtempSync(join(tmpdir(),"budget-tiny-"));
 try{
  mkdirSync(join(root,".cache","b"),{recursive:true});const rustDirectory=join(root,policy.partitions.rust.directory);mkdirSync(rustDirectory,{recursive:true});writeFileSync(join(rustDirectory,"image.json"),JSON.stringify({maximumPhysicalBytes:policy.partitions.rust.capacityBytes}));
  const declared=policy.partitions.dependencies,directory=join(root,declared.directory);mkdirSync(directory,{recursive:true});writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:33554432}));
  expect(pinnedPartitionCapacityV1(directory,declared.capacityBytes)).toBe(33554432);
  const budget=repositoryCacheBudgetV1(root);expect(budget.partitions.dependencies.maximumLogicalBytes).toBeGreaterThan(0);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the essential partitions are the authored flag the native readers also use",()=>{
  expect([...essentialRepositoryCachePartitionsV1(policy as never)].sort()).toEqual(["leases","rust"]);
  expect(readRepositoryCacheBudgetV1(policy).partitions.products.directory).toBe(".cache/b/p");
});

