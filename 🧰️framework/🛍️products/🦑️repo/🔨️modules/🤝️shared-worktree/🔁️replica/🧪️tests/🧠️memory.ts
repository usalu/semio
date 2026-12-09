import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {memoryBudgetMegabytesV1,sampleMemoryV1} from "../🧠️memory/🟦️.ts";
import {clashKeyV1} from "../⚖️clash/🟦️.ts";
import {tablesV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {requireResilienceShapeV1} from "../../🛡️resilience/🟦️.ts";

setDefaultTimeout(280_000);
const entries=200_000,scratch:string[]=[],megabyte=1048576;
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hlc="1700000000000-000000-o",sha=(index:number):string=>(index+1).toString(16).padStart(64,"0");
const casings=["Alpha","alpha","ALPHA","aLpHa"];
const pathOf=(index:number):string=>{
 const top=index%40,mid=Math.floor(index/40)%50,leaf=Math.floor(index/2000)%100,style=casings[(top+mid)%4]!;
 return `${style}${top}/Mid${mid%7===0?"":"x"}${mid}/${casings[(leaf+top)%4]!}${leaf}/file${index}.ts`;
};
const settled=():number=>{Bun.gc(true);const usage=process.memoryUsage();return usage.heapUsed+usage.external-usage.arrayBuffers;};
const heapOf=():number=>{Bun.gc(true);return process.memoryUsage().heapUsed;};
const exact=(paths:Iterable<string>):Map<string,number>=>{
 const counts=new Map<string,number>();
 for(const path of paths){const key=clashKeyV1(path);for(let cut=key.lastIndexOf("/");cut>0;cut=key.lastIndexOf("/",cut-1)){const parent=key.slice(0,cut);counts.set(parent,(counts.get(parent)??0)+1);}}
 return counts;
};
const accented=2000;
const accentedPathOf=(index:number):string=>`${index%2===0?"Édition":"édition"}${index%7}/${index%3===0?"ÉCOLE":"école"}${index%5}/datei${index}.md`;
const putPath=(tables:ReturnType<typeof tablesV1>,path:string,index:number):number=>{
 const id=tables.book.intern(path);
 tables.files.write(id,{hlc,operation:"put",sha256:sha(index),bytes:index,executable:false,mtimeMs:0});
 return id;
};
const put=(tables:ReturnType<typeof tablesV1>,index:number):number=>putPath(tables,pathOf(index),index);

test("the folded-directory filter of 200,000 entries equals an exact count, is built once and holds a fixed memory bound",()=>{
 const before=heapOf(),tables=tablesV1();
 for(let index=0;index<entries;index++)put(tables,index);
 const live=new Set<string>();
 for(let index=0;index<entries;index++)live.add(pathOf(index));
 for(let index=0;index<accented;index++){putPath(tables,accentedPathOf(index),entries+index);live.add(accentedPathOf(index));}
 const tableBytes=heapOf()-before,perPath=tableBytes/entries;
 const afterTables=heapOf();
 const first=tables.files.foldedBelow("alpha0");
 const filterBytes=heapOf()-afterTables;
 expect(first).toBeGreaterThan(0);
 expect(tables.files.directories.ready).toBe(true);
 const slotBytes=(2<<schema.definitions.FoldedDirectories.const.slotBits)*4;
 expect(filterBytes).toBeLessThan(slotBytes+4*megabyte);
 expect(perPath).toBeLessThan(450);
 expect(tables.files.foldedBelow("édition0")).toBeGreaterThan(0);
 const oracle=exact(live),keys=[...oracle.keys()];
 expect(keys.length).toBeGreaterThan(1000);
 let wrong=0;
 for(const key of keys){const found=tables.files.foldedBelow(key);if(found<oracle.get(key)!)throw Error(`filter hides a file below ${key}`);if(found!==oracle.get(key))wrong++;}
 expect(wrong).toBeLessThanOrEqual(Math.ceil(keys.length*0.01));
 let absent=0;
 for(let index=0;index<20_000;index++)if(tables.files.foldedBelow(`nowhere${index}/deep${index%97}`)>0)absent++;
 expect(absent).toBeLessThan(20_000*0.02);
 const steady=heapOf();
 for(let index=0;index<entries;index+=2){const path=pathOf(index);tables.files.clearId(tables.book.find(path)!);live.delete(path);}
 for(let index=1;index<entries;index+=4){tables.files.write(tables.book.find(pathOf(index))!,{hlc,operation:"delete"});live.delete(pathOf(index));}
 for(let index=entries;index<entries+30_000;index++){put(tables,index);live.add(pathOf(index));}
 const after=exact(live);
 expect(tables.files.directories.ready).toBe(true);
 for(const [key,count] of after)if(tables.files.foldedBelow(key)<count)throw Error(`filter hides a file below ${key} after writes`);
 let removed=0,stale=0;
 for(const key of oracle.keys())if(!after.has(key)){removed++;if(tables.files.foldedBelow(key)>0)stale++;}
 expect(stale).toBeLessThanOrEqual(Math.ceil(removed*0.02));
 const grown=heapOf()-steady;
 console.log("memory",JSON.stringify({perPath:Math.round(perPath),filterMegabytes:Math.round(filterBytes/megabyte),grownMegabytes:Math.round(grown/megabyte),directories:keys.length,removed,stale}));
 expect(grown).toBeLessThan(40*megabyte);
 tables.files.adopt(tables.files.columns(tables.files.flags.length),tables.files.fold,tables.files.shared);
 expect(tables.files.directories.ready).toBe(false);
 for(const [key,count] of after)if(tables.files.foldedBelow(key)<count)throw Error(`filter hides a file below ${key} after adopt`);
});

const python=testPythonV1();
(python===null?test.skip:test)("an independent Python count of the same 200,000 paths agrees with the filter on every directory",()=>{
 const directory=mkdtempSync(join(tmpdir(),"replica-memory-"));scratch.push(directory);
 const tables=tablesV1(),paths:string[]=[];
 for(let index=0;index<entries;index++){put(tables,index);paths.push(pathOf(index));}
 for(let index=0;index<accented;index++){putPath(tables,accentedPathOf(index),entries+index);paths.push(accentedPathOf(index));}
 const oracle=exact(paths),keys=[...oracle.keys()];
 writeFileSync(join(directory,"paths.txt"),paths.join("\n")+"\n");writeFileSync(join(directory,"keys.txt"),keys.join("\n")+"\n");
 const run=Bun.spawnSync([python!,join(import.meta.dirname,"🧠️memory.py"),join(directory,"paths.txt"),join(directory,"keys.txt")]);
 expect(run.exitCode).toBe(0);
 const counted=JSON.parse(run.stdout.toString()) as number[];
 expect(counted.length).toBe(keys.length);
 keys.forEach((key,index)=>{expect(oracle.get(key)).toBe(counted[index]);expect(tables.files.foldedBelow(key)).toBeGreaterThanOrEqual(counted[index]!);});
});

test("the budget grows with the paths of the book, the verdict reads the footprint and falls back to the resident set",async()=>{
 const rule=schema.definitions.MemoryBudget.const;
 expect(memoryBudgetMegabytesV1(0)).toBe(rule.baseMegabytes);
 expect(memoryBudgetMegabytesV1(1_174_642)).toBe(Math.ceil(rule.baseMegabytes+rule.megabytesPerThousandPaths*1174.642));
 expect(memoryBudgetMegabytesV1(2_000_000)).toBeGreaterThan(memoryBudgetMegabytesV1(1_000_000));
 const roomy=await sampleMemoryV1(1_000_000,async()=>100),tight=await sampleMemoryV1(1_000_000,async()=>memoryBudgetMegabytesV1(1_000_000)+1),unreadable=await sampleMemoryV1(1_000_000,async()=>null),broken=await sampleMemoryV1(1_000_000,async()=>{throw Error("no footprint");});
 expect(roomy.over).toBe(false);expect(roomy.sample.footprintMegabytes).toBe(100);
 expect(tight.over).toBe(true);
 expect(unreadable.sample.footprintMegabytes).toBe(unreadable.sample.residentMegabytes);
 expect(broken.sample.footprintMegabytes).toBe(broken.sample.residentMegabytes);
 expect(roomy.sample.budgetMegabytes).toBe(memoryBudgetMegabytesV1(1_000_000));
 expect(()=>requireResilienceShapeV1("Beat",{version:1,pid:1,startMs:1,parent:1,startedMs:1,wallMs:1,phase:"run",base:"/x",source:"worktree",lagMs:0,memory:roomy.sample},"Closed beat required")).not.toThrow();
 expect(()=>requireResilienceShapeV1("Beat",{version:1,pid:1,startMs:1,parent:1,startedMs:1,wallMs:1,phase:"run",base:"/x",source:"worktree",lagMs:0,memory:{...roomy.sample,extra:1}},"Closed beat required")).toThrow();
});
