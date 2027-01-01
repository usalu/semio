/** 🧱️ Contract: the `repository-partitions` class takes nothing above the hard floor, lists in a dry run what would go and changes nothing, removes only rebuildable partitions that no live process holds, and reports what it keeps with its reason; it shares the emergency tier of the fleet gate and its language-agnostic vectors.
 * @see ../🟦️.ts
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧪️tests/🧫️fixtures/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,openSync,closeSync,readdirSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{collectRepositoryPartitionsV1,REPOSITORY_PARTITIONS_FLOOR_V1,REPOSITORY_PARTITIONS_POLICY_V1}from"../🟦️.ts";
import{FLEET_COLLECT_CLASSES_V1,FLEET_COLLECT_POLICY_V1}from"../../🟦️.ts";
import{realFleetCollectorsV1}from"../../🔌️real/🟦️.ts";
import{emergencyPortsV1}from"../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🟨️.mjs";
import catalog from"../../../⚙️operations/🔣️catalog.json"with{type:"json"};

const GIB=2**30,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const file=(path:string,bytes:number)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,Buffer.alloc(bytes,1));};
const build=()=>{
 const root=mkdtempSync(join(tmpdir(),"repository-partitions-"));scratch.push(root);
 file(join(root,".cache","b","p","m","a.bin"),300_000);file(join(root,".cache","b","n","m","b.bin"),200_000);file(join(root,".cache","b","o","m","c.bin"),100_000);file(join(root,".cache","b","t","m","tools.bin"),9_000);file(join(root,".r","u","unit.bin"),400_000);mkdirSync(join(root,".cache","b","c"),{recursive:true});
 return root;
};
const ports=(root:string,rows:{pid:number;command:string;path:string}[]=[])=>{
 const real=emergencyPortsV1(REPOSITORY_PARTITIONS_POLICY_V1,()=>0),left=()=>["p","n","o"].filter(name=>existsSync(join(root,".cache","b",name))).length+(readdirSync(join(root,".r","u")).length>0?1:0);
 return{...real,free:()=>left()===0?40*GIB:2*GIB,open:()=>rows,mounts:()=>[],self:[]};
};
const run=(root:string,dryRun:boolean,extra:object={})=>collectRepositoryPartitionsV1(root,ports(root,(extra as {rows?:{pid:number;command:string;path:string}[]}).rows),{dryRun,signal:new AbortController().signal,...extra});

test("the class is a closed explicit class and the catalog and the real collectors name it",()=>{
 expect(FLEET_COLLECT_POLICY_V1.explicitClasses).toContain("repository-partitions");expect(FLEET_COLLECT_POLICY_V1.classes).not.toContain("repository-partitions");
 expect(FLEET_COLLECT_CLASSES_V1).toContain("repository-partitions");
 const find=(value:unknown):{valueName?:string}|undefined=>{if(Array.isArray(value)){for(const row of value){const hit=find(row);if(hit!==undefined)return hit;}return undefined;}if(value!==null&&typeof value==="object"){const row=value as {name?:string;valueName?:string};if(row.name==="--what")return row;for(const inner of Object.values(row)){const hit=find(inner);if(hit!==undefined)return hit;}}return undefined;};
 expect(find(catalog)!.valueName!.split("|")).toContain("repository-partitions");
 expect(Object.keys(realFleetCollectorsV1({root:build(),environment:process.env}))).toContain("repository-partitions");
 expect(REPOSITORY_PARTITIONS_FLOOR_V1.floorBytes).toBe(24*GIB);
});

test("above the hard floor the class takes nothing and says why",async()=>{
 const root=build(),lines:string[]=[],base=ports(root);
 const outcome=await collectRepositoryPartitionsV1(root,{...base,free:()=>30*GIB},{dryRun:false,signal:new AbortController().signal,report:line=>lines.push(line)});
 expect(outcome).toMatchObject({bytes:0,items:[],kept:[{reason:"partition-above-floor"}]});expect(existsSync(join(root,".cache","b","p"))).toBe(true);expect(lines[0]).toContain(" / ");
});

test("a dry run lists what would go and changes nothing, a real run removes it and keeps tools",async()=>{
 const root=build(),dry=await run(root,true);
 expect(dry.items!.map(row=>row.path).sort()).toEqual(["diagnostics","nx","products","unit-cache"]);expect(dry.bytes).toBeGreaterThanOrEqual(1_000_000);
 expect(existsSync(join(root,".cache","b","p"))).toBe(true);
 const done=await run(root,false);
 expect(done.items!.map(row=>row.path).sort()).toEqual(["diagnostics","nx","products","unit-cache"]);expect(done.bytes).toBeGreaterThanOrEqual(1_000_000);
 expect(existsSync(join(root,".cache","b","p"))).toBe(false);expect(existsSync(join(root,".cache","b","t"))).toBe(true);expect(readdirSync(join(root,".r","u"))).toEqual([]);
});

test("a held partition is kept with its reason and a cancel ends the class",async()=>{
 const root=build(),held=await run(root,false,{rows:[{pid:99,command:"node",path:join(root,".cache","b","p","m","a.bin")}]});
 expect(held.keptItems).toEqual([expect.objectContaining({path:"products",reason:"partition-held"})]);expect(held.kept).toEqual([expect.objectContaining({reason:"partition-held",count:1})]);
 expect(existsSync(join(root,".cache","b","p"))).toBe(true);
 const stop=new AbortController();stop.abort();
 await expect(collectRepositoryPartitionsV1(root,ports(root),{dryRun:false,signal:stop.signal})).rejects.toThrow();
});

const LEASES=join(import.meta.dirname,"../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts"),POLICY=REPOSITORY_PARTITIONS_POLICY_V1;
const leased=()=>{const root=build(),directory=join(root,POLICY.nativeRoot,...POLICY.leasePartitionDirectory,...POLICY.leaseMountedDirectory);mkdirSync(directory,{recursive:true});return{root,directory,resource:(name:string)=>POLICY.leaseResourcePrefix+join(root,".cache","b",name)};};
const BUILDER=`const{acquireResourceLease}=await import(process.argv[1]);try{const lease=await acquireResourceLease({directory:process.argv[2],resource:process.argv[3],mode:"shared",signal:new AbortController().signal,timeoutMs:0});console.log("held");if(process.argv[4]==="stay")for await(const _ of process.stdin);lease.release();}catch(error){console.log(error.code??String(error));}`;
const tries=(directory:string,resource:string)=>spawnSync(process.execPath,["-e",BUILDER,LEASES,directory,resource,"go"],{encoding:"utf8",timeout:30_000}).stdout.trim();
const real=()=>emergencyPortsV1(POLICY,()=>0);

test.skipIf(process.platform==="win32")("a real run holds the lease of a store from its last look to the move, and no longer",async()=>{
 const{root,directory,resource}=leased(),base=ports(root),machine=real(),during:string[]=[],later:string[]=[];
 const done=await collectRepositoryPartitionsV1(root,{...base,open:machine.open,fresh:machine.fresh,self:machine.self,rename:(from,to)=>{during.push(tries(directory,POLICY.leaseResourcePrefix+from));base.rename(from,to);},empty:(path,deadline,cancelled)=>{if(path.includes("birth-")&&later.length===0)later.push(...["p","n","o"].filter(name=>!existsSync(join(root,".cache","b",name))).map(name=>tries(directory,resource(name))));return base.empty(path,deadline,cancelled);}},{dryRun:false,signal:new AbortController().signal});
 expect(during.length).toBeGreaterThan(0);expect(new Set(during)).toEqual(new Set(["SEMIO_LEASE_TIMEOUT"]));expect(later).toEqual(["held"]);
 expect(done.items!.map(row=>row.path).sort()).toEqual(["diagnostics","nx","products","unit-cache"]);for(const name of ["p","n","o"])expect(tries(directory,resource(name))).toBe("held");
},120_000);

test.skipIf(process.platform==="win32")("a store that a build has booked stays, the others go",async()=>{
 const{root,directory,resource}=leased(),builder=Bun.spawn([process.execPath,"-e",BUILDER,LEASES,directory,resource("p"),"stay"],{stdin:"pipe",stdout:"pipe"});
 try{
  const reader=builder.stdout.getReader();expect(new TextDecoder().decode((await reader.read()).value).trim()).toBe("held");
  const done=await run(root,false);
  expect(done.keptItems).toContainEqual(expect.objectContaining({path:"products",reason:"partition-leased"}));expect(existsSync(join(root,".cache","b","p","m","a.bin"))).toBe(true);expect(existsSync(join(root,".cache","b","n"))).toBe(false);
 }finally{builder.stdin.end();await builder.exited;}
},120_000);

test.skipIf(process.platform==="win32")("a program that opens the store between the last look and the move gets its store back",async()=>{
 const{root,directory,resource}=leased(),base=ports(root),machine=real(),target=join(root,".cache","b","p"),open:number[]=[],programs:ReturnType<typeof Bun.spawn>[]=[];
 try{
  const done=await collectRepositoryPartitionsV1(root,{...base,open:machine.open,fresh:machine.fresh,self:machine.self,rename:(from,to)=>{if(from===target&&programs.length===0){open.push(openSync(join(target,"m","a.bin"),"r"));programs.push(Bun.spawn(["/bin/sleep","60"],{stdin:open[0]!}));}base.rename(from,to);}},{dryRun:false,signal:new AbortController().signal});
  expect(programs).toHaveLength(1);expect(programs[0]!.exitCode).toBeNull();
  expect(done.keptItems).toContainEqual(expect.objectContaining({path:"products",reason:"partition-held"}));expect(done.items!.map(row=>row.path)).not.toContain("products");
  expect(readFileSync(join(target,"m","a.bin")).length).toBe(300_000);expect(readdirSync(join(root,".cache","b")).filter(name=>name.startsWith("birth-"))).toEqual([]);expect(existsSync(join(root,".cache","b","n"))).toBe(false);
  expect(tries(directory,resource("p"))).toBe("held");
 }finally{for(const program of programs){program.kill();await program.exited;}for(const descriptor of open)closeSync(descriptor);}
},120_000);

test("a store opened meanwhile whose name is taken again stays aside, both whole",async()=>{
 const{root}=leased(),base=ports(root),target=join(root,".cache","b","p"),rows:{pid:number;command:string;path:string}[]=[];
 const done=await collectRepositoryPartitionsV1(root,{...base,open:()=>rows,rename:(from,to)=>{base.rename(from,to);if(from===target&&rows.length===0){rows.push({pid:99,command:"node",path:join(to,"m","a.bin")});file(join(target,"m","new.bin"),10);}}},{dryRun:false,signal:new AbortController().signal});
 const aside=readdirSync(join(root,".cache","b")).filter(name=>name.startsWith("birth-"));
 expect(aside).toHaveLength(1);expect(existsSync(join(root,".cache","b",aside[0]!,"m","a.bin"))).toBe(true);expect(existsSync(join(target,"m","new.bin"))).toBe(true);expect(done.keptItems).toContainEqual(expect.objectContaining({path:"products",reason:"partition-held"}));
});
