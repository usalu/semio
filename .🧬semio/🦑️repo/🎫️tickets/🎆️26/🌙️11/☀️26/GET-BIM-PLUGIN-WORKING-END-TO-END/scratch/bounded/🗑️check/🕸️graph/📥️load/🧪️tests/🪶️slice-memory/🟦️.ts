/** 🪶️ Contract: what a slice worker keeps per observation row, per memo row, per loaded witness, per registry read and after its first owner stays within the declared bytes. The weak row pool adds a bounded overhead to a freshly parsed row whatever the length of its path (its key is a number, never the text of the row), it leaves exactly the distinct rows an independent model counts, and two rows that differ only in one stamp field are never merged.
 * @see ../../../../👁️observation/🔢️row-table/🟨️.mjs `createRowPoolV1`
 * @see ./🔣️.json */
import{expect,test}from"bun:test";
import{heapStats}from"bun:jsc";
import{spawnSync}from"node:child_process";
import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{createRowPoolV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/🔢️row-table/🟨️.mjs";
import{createPackedRowStoreV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🗜️packed-rows/🟨️.mjs";
import{packAdmissionMemoV1,readAdmissionMemoV1,writeAdmissionMemoV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🟦️.ts";
import{createClosureGraphV1,loadClosureGraphSyncV1,moduleNodeDigestV1,saveClosureGraphV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️inference/🧭️script-inputs/🌳️closure-graph/🟨️.mjs";
import{graphStringInternerV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🟨️.mjs";
import{readBuildOwnerRegistryTextV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🟦️.ts";
import{isMachineLocalPathV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/👁️observation/📂️source-names/🟨️.mjs";
import budget from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️load/🧪️tests/🪶️slice-memory/🔣️.json";
import schema from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🕸️graph/📥️load/🧪️tests/🪶️slice-memory/🧬️schema/🔣️.json";

type Row={kind:string;path:string;fact:unknown};
const live=()=>{Bun.gc(true);Bun.gc(true);const stats=heapStats();return stats.heapSize+stats.extraMemorySize;};
const kinds=["lstat","exists","readdir","file"];
const rowText=(count:number,characters:number,duplicates=false):string=>{
 const make=(at:number):Row=>{
  const path=("/🧰️framework/🛍️products/🦑️repo/🔨️modules/📦️owner-"+at+"/").padEnd(characters-12,"🟦️src/").slice(0,characters-12)+"/part-"+String(at).padStart(6,"0")+".ts",kind=kinds[at%kinds.length]!;
  const fact=kind==="exists"?at%3!==0:kind==="readdir"?["a-"+at,"b-"+at]:{size:1000+at,mtimeMs:1795550000000+at,ctimeMs:1795550000000+at,ino:at,sha256:(at.toString(16)+"0".repeat(64)).slice(0,64)};
  return{kind,path,fact};
 };
 return JSON.stringify(Array.from({length:count},(_,at)=>make(duplicates&&at>0&&at%budget.rowPool.duplicateEvery===0?at-1:at)));
};
const retained=(text:string,pooled:boolean)=>{
 const before=live(),rows=JSON.parse(text) as Row[],pool=createRowPoolV1<Row>(),kept=pooled?pool.rows(rows):rows;
 globalThis.keepRows=[kept,pool];
 const after=live();
 if(process.env.SLICE_MEMORY_REPORT)console.log(JSON.stringify({pooled,characters:(JSON.parse(text) as Row[])[0]!.path.length,bytesPerRow:Math.round((after-before)/rows.length)}));
 return{bytes:(after-before)/rows.length,rows:kept};
};
declare global{var keepRows:unknown;}

test("the budget is closed under its schema",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(schema,budget),JSON.stringify(ajv.errors)).toBe(true);
});

for(const[run,characters]of budget.rowPool.pathCharacters.entries())test("a pooled row costs the declared bytes and the pool adds a bounded overhead for paths of "+characters+" characters",()=>{
 const text=rowText(budget.rowPool.rows,characters),raw=retained(text,false),rawBytes=raw.bytes;globalThis.keepRows=undefined;
 const pooled=retained(text,true);
 expect(pooled.bytes,"bytes per pooled row").toBeLessThan(budget.rowPool.maximumBytesPerRow[run]!);
 expect(pooled.bytes-rawBytes,"pool overhead per row over a freshly parsed row").toBeLessThan(budget.rowPool.maximumOverheadBytesPerRow);
 globalThis.keepRows=undefined;
});

test("the pool leaves the distinct rows of an independent model and never merges rows that differ in one stamp field",()=>{
 const text=rowText(budget.rowPool.rows,budget.rowPool.pathCharacters[0]!,true),rows=createRowPoolV1<Row>().rows(JSON.parse(text) as Row[]);
 expect(new Set(rows).size).toBe(new Set((JSON.parse(text) as Row[]).map(row=>JSON.stringify(row))).size);
 const pool=createRowPoolV1<Row>(),stamp=(ino:number):Row=>({kind:"file",path:"/w/a.ts",fact:{size:1,mtimeMs:2,ctimeMs:3,ino,sha256:"a".repeat(64)}});
 const first=pool.share(stamp(1)),second=pool.share(stamp(2)),again=pool.share(stamp(1));
 expect(second).not.toBe(first);expect(again).toBe(first);
});

test("rows whose keys collide are never merged: the second stays its own instance and a row equal to the pooled one is still the pooled instance",()=>{
 const pool=createRowPoolV1<Row>({hash:()=>1}),first:Row={kind:"exists",path:"/w/a",fact:true},other:Row={kind:"exists",path:"/w/b",fact:true};
 const pooled=pool.share(first),separate=pool.share(other);
 expect(pooled).toBe(first);expect(separate).toBe(other);expect(separate).not.toBe(pooled);
 expect(pool.share({kind:"exists",path:"/w/a",fact:true})).toBe(first);
 expect(pool.share({kind:"exists",path:"/w/b",fact:true})).not.toBe(first);
});

const memoRows=(count:number,characters:number):Row[]=>Array.from({length:count},(_,at)=>{
 const directory="/Users/someone/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📦️group-"+(at%500)+"/",name="🟦️part-"+at+"-",path=directory+name.padEnd(Math.max(name.length,characters-directory.length-3),"x")+".ts",kind=kinds[at%kinds.length]!;
 return{kind,path,fact:kind==="exists"?at%3!==0:kind==="readdir"?["a-"+at,"b-"+at]:{size:1000+at,mtimeMs:1795550000000+at,ctimeMs:1795550000000+at,ino:at,sha256:(at.toString(16)+"0".repeat(64)).slice(0,64)}};
});
const settled=async()=>{await new Promise(resolve=>setTimeout(resolve,60));return live();};
const report=(name:string,value:unknown)=>{if(process.env.SLICE_MEMORY_REPORT)console.log(JSON.stringify({[name]:value}));};
declare global{var keepMemo:unknown;}

test("a stored memo read holds its observations as numbers: a few bytes per row over rows the store already has, less than the rows as objects over an empty store",async()=>{
 const{rows:count,pathCharacters,maximumHotBytesPerRow,maximumColdBytesPerRow,maximumColdShareOfObjects}=budget.memoRows,directory=mkdtempSync(join(tmpdir(),"slice-memo-rows-")),path=join(directory,"s.admission.json"),format="f".repeat(64),accept=(value:{format:string})=>value.format===format;
 try{
  const hot=createPackedRowStoreV1();
  {
   const rows=memoRows(count,pathCharacters);
   const memo=packAdmissionMemoV1({format,scope:"slice",admission:{owners:[],files:[],targets:{},inputs:{},catalogProviders:[]},observations:rows,owners:[],store:hot});
   expect(await writeAdmissionMemoV1(path,memo,2**40)).toBe(true);
  }
  const text=JSON.stringify(JSON.parse(await Bun.file(path).text()).observations);
  const objectsBefore=await settled();globalThis.keepMemo=JSON.parse(text);const objectBytes=((await settled())-objectsBefore)/count;globalThis.keepMemo=undefined;
  const hotBefore=await settled(),hotRead=(await readAdmissionMemoV1(path,"slice",accept,hot))!;globalThis.keepMemo=hotRead;const hotBytes=((await settled())-hotBefore)/count;
  expect(hotRead.observations.length).toBe(count);await hotRead.close();globalThis.keepMemo=undefined;
  const coldBefore=await settled(),coldRead=(await readAdmissionMemoV1(path,"slice",accept,createPackedRowStoreV1()))!;globalThis.keepMemo=coldRead;const coldBytes=((await settled())-coldBefore)/count;
  expect(coldRead.observations.length).toBe(count);await coldRead.close();globalThis.keepMemo=undefined;
  report("memoRows",{objectBytes:Math.round(objectBytes),hotBytes:Math.round(hotBytes),coldBytes:Math.round(coldBytes)});
  expect(hotBytes,"bytes per memo row over a store that has the rows").toBeLessThan(maximumHotBytesPerRow);
  expect(coldBytes,"bytes per memo row over an empty store").toBeLessThan(maximumColdBytesPerRow);
  expect(coldBytes,"cold packed bytes per row against the same rows as objects").toBeLessThan(objectBytes*maximumColdShareOfObjects);
 }finally{globalThis.keepMemo=undefined;rmSync(directory,{recursive:true,force:true});}
});

test("a loaded closure graph leaves no table behind: its typed rows are shared while it lives and are free once it is dropped",async()=>{
 const{nodes,typedRowsPerNode,maximumRetainedBytesPerTypedRow}=budget.witnessLoad,directory=mkdtempSync(join(tmpdir(),"slice-witness-load-"));
 try{
  const graph=createClosureGraphV1();
  graph.update(Array.from({length:nodes},(_,node)=>({key:"n"+node,name:"n"+node,kind:"module",digest:moduleNodeDigestV1({key:"n"+node}),edges:[] as string[],extra:{witness:{paths:["/own/"+node],tuples:["1:"+node+":1:1:33188"],typed:Array.from({length:typedRowsPerNode},(_,at)=>["lstat","/w/dir"+(node%97)+"/node-"+node+"/file-"+at+".ts",at%2===0?"file":true]),code:[],live:[]},urls:[],sha256:null,provider:"p"}})));
  await saveClosureGraphV1(graph,directory);
  graphStringInternerV1.clear();
  const before=await settled();
  {const loaded=loadClosureGraphSyncV1(directory)!;expect((loaded.get("n0")!.extra as {witness:{typed:readonly unknown[]}}).witness.typed.length).toBe(typedRowsPerNode);}
  graphStringInternerV1.clear();
  const retained=((await settled())-before)/(nodes*typedRowsPerNode);
  report("witnessLoad",{retainedBytesPerTypedRow:+retained.toFixed(2)});
  expect(retained,"bytes per typed row that a dropped graph leaves in process-wide tables").toBeLessThan(maximumRetainedBytesPerTypedRow);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("reading the registry file text again is the registry of the first read, and a changed text is a new registry",async()=>{
 const{owners,reads,maximumAddedCopies}=budget.registry,make=(suffix:string)=>JSON.stringify({version:1,owners:Array.from({length:owners},(_,at)=>({name:"@w/owner-"+at+suffix,root:"w/👷️group-"+(at%50)+"/📦️owner-"+at,manifest:"w/👷️group-"+(at%50)+"/📦️owner-"+at+"/📋️project.json",packages:[]})),catalogProviders:[]});
 const text=make("");
 const single=await settled(),first=readBuildOwnerRegistryTextV1(text),one=(await settled())-single;
 expect(one,"bytes of one admitted registry").toBeGreaterThan(owners*100);
 const copyOfText=make(""),many=await settled(),held=Array.from({length:reads},()=>readBuildOwnerRegistryTextV1(copyOfText)),added=((await settled())-many)/one;
 expect(new Set(held).size).toBe(1);expect(held[0]).toBe(first);
 report("registry",{oneCopyMegabytes:+(one/1048576).toFixed(1),addedCopies:+added.toFixed(2)});
 expect(added,"copies of one registry that "+reads+" more reads of the same text add").toBeLessThan(maximumAddedCopies);
 const moved=readBuildOwnerRegistryTextV1(make("-moved"));expect(moved).not.toBe(first);expect(moved.owners[0]!.name).toBe("@w/owner-0-moved");
});

test("the verdict memo of machine-local paths holds one text per directory, never one per file",async()=>{
 const{directories,filesPerDirectory,maximumRetainedBytesPerFile}=budget.machineLocalMemo,files=directories*filesPerDirectory;
 const ask=(local:boolean)=>{let found=0;for(let directory=0;directory<directories;directory++){const base="/Users/someone/Documents/workspace/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"+(local&&directory%5===0?"🤖️generated/":"")+"🕸️graph/📥️load/📦️group-"+directory+"/";for(let at=0;at<filesPerDirectory;at++)if(isMachineLocalPathV1(base+"🟦️src-"+at+"-"+"x".repeat(60)+".ts"))found++;}return found;};
 ask(false);
 const before=await settled();const local=ask(true);const retained=((await settled())-before)/files;
 report("machineLocalMemo",{retainedBytesPerFile:+retained.toFixed(2)});
 expect(local).toBe(files/5);
 expect(retained,"bytes per asked file that the memo keeps").toBeLessThan(maximumRetainedBytesPerFile);
 expect(isMachineLocalPathV1("a.ts")).toBe(false);expect(isMachineLocalPathV1("/w/🤖️generated/a.ts")).toBe(true);expect(isMachineLocalPathV1("/w/🤖️generated")).toBe(false);expect(isMachineLocalPathV1("/w/🤖️generated",true)).toBe(true);expect(isMachineLocalPathV1("C:\\w\\🤖️generated\\a.ts")).toBe(true);expect(isMachineLocalPathV1("/w/a/b.ts")).toBe(false);expect(isMachineLocalPathV1("/w/a/",true)).toBe(false);
});

test("a slice worker holds the declared memory after its first owner, and after the caches the host releases between waves are dropped",()=>{
 const{owner,stride,maximumMegabytes,maximumReleasedMegabytes,maximumObjects}=budget.firstOwner;
 const run=spawnSync(process.execPath,[fileURLToPath(new URL("./🔭️first-owner/🟨️.mjs",import.meta.url)),String(owner),String(stride)],{encoding:"utf8",timeout:270_000,env:{...process.env,SEMIO_TEST_ARTIFACT_DIR:process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()}});
 expect(run.status,run.stderr.slice(-400)).toBe(0);
 const result=JSON.parse(run.stdout.trim().split("\n").at(-1)!) as {skipped?:string;rows:number;firstOwnerMegabytes:number;firstOwnerObjects:number;releasedMegabytes:number};
 if(result.skipped!==undefined)return;
 report("firstOwner",result);
 expect(result.rows,"rows of the first owner").toBeGreaterThan(0);
 expect(result.firstOwnerMegabytes,"megabytes after the first owner").toBeLessThan(maximumMegabytes);
 expect(result.releasedMegabytes,"megabytes after the host released the caches").toBeLessThan(maximumReleasedMegabytes);
 expect(result.firstOwnerObjects,"heap objects after the first owner").toBeLessThan(maximumObjects);
},280_000);

test("a slice worker stays within the declared heap after one owner and after four owners, so a regression of the bounded slice read fails here",()=>{
 const{owner,stride,owners,maximumFirstMegabytes,maximumLastMegabytes,maximumGrowthAfterSecondMegabytesPerOwner,maximumReleasedMegabytes}=budget.ownerSeries;
 const run=spawnSync(process.execPath,[fileURLToPath(new URL("./🔭️owners/🟨️.mjs",import.meta.url)),String(owner),String(stride)],{encoding:"utf8",timeout:540_000,env:{...process.env,PROBE_OWNERS:String(owners),SEMIO_TEST_ARTIFACT_DIR:process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()}});
 expect(run.status,run.stderr.slice(-400)).toBe(0);
 const result=JSON.parse(run.stdout.trim().split("\n").at(-1)!) as {skipped?:string;series:{rows:number;megabytes:number}[];releasedMegabytes:number};
 if(result.skipped!==undefined)return;
 report("ownerSeries",result);
 expect(result.series.length,"owners read").toBe(owners);
 expect(result.series[0]!.rows,"rows of the first owner").toBeGreaterThan(0);
 expect(result.series[0]!.megabytes,"megabytes after the first owner").toBeLessThan(maximumFirstMegabytes);
 expect(result.series.at(-1)!.megabytes,"megabytes after the last owner").toBeLessThan(maximumLastMegabytes);
 const growth=(result.series.at(-1)!.megabytes-result.series[1]!.megabytes)/(owners-2);
 expect(growth,"megabytes each owner after the second adds").toBeLessThan(maximumGrowthAfterSecondMegabytesPerOwner);
 expect(result.releasedMegabytes,"megabytes after the host released the caches").toBeLessThan(maximumReleasedMegabytes);
},560_000);
