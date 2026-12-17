/** 🧱️ Contract: the `repository-partitions` class takes nothing above the hard floor, lists in a dry run what would go and changes nothing, removes only rebuildable partitions that no live process holds, and reports what it keeps with its reason; it shares the emergency tier of the fleet gate and its language-agnostic vectors.
 * @see ../🟦️.ts
 * @see ../../../../../🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🚨️emergency/🧪️tests/🧫️fixtures/🔣️.json */
import{afterEach,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync}from"node:fs";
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
