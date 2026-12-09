import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{appendFileSync,mkdtempSync,readFileSync,rmSync,statSync,truncateSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
/** 🪶 Contract: the bounded-heap building blocks of a slice read (paged string table, path-id rows, owner spill, heap-budget batch, columnar witnesses, lazy project nodes) equal their Python oracles and keep their invariants.
 * @see ../📄️paged-strings/🟨️.mjs */
import{createPagedStringTableV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/📄️paged-strings/🟨️.mjs";
import{createColumnarRowsV1,distinctPathIdsV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/📊️columnar-rows/🟨️.mjs";
import{openOwnerSpillV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/💾️owner-spill/🟨️.mjs";
import{perOwnerPeakV1,sliceBatchSizeV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/🧮️batch-budget/🟨️.mjs";
import{columnarWitnessV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/🧱️columnar-witness/🟨️.mjs";
import{createLazyProjectsV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/💤️lazy-projects/🟨️.mjs";
import strings from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/🧪️tests/vectors/strings.json";
import batch from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/🧪️tests/vectors/batch.json";

const here=fileURLToPath(new URL(".",import.meta.url));
const oracle=(file:string,input:unknown)=>{const run=spawnSync("python3",["-I",join(here,"vectors",file)],{input:JSON.stringify(input),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const scratch=()=>mkdtempSync(join(tmpdir(),"bounded-"));

test("string ids equal the Python oracle: dense, first occurrence order, lossless",()=>{
 const expected=oracle("oracle-strings.py",strings);
 strings.cases.forEach((item,at)=>{
  const directory=scratch(),table=createPagedStringTableV1({file:join(directory,"s.bin"),cacheEntries:2});
  try{
   const ids=item.texts.map(text=>table.intern(text));
   expect(ids,item.name).toEqual(expected[at].ids);expect(table.size).toBe(expected[at].size);
   item.texts.forEach((text,index)=>expect(table.at(ids[index]!)).toBe(text));
  }finally{table.close({remove:true});rmSync(directory,{recursive:true,force:true});}
 });
});

test("the table survives growth, a tiny cache and a buffer smaller than its texts",()=>{
 const directory=scratch(),table=createPagedStringTableV1({file:join(directory,"s.bin"),cacheEntries:3,bufferBytes:64});
 try{
  const texts=Array.from({length:5000},(_,at)=>"/path/"+(at%1700)+"/"+"x".repeat(at%97));
  const ids=texts.map(text=>table.intern(text));
  const distinct=new Set(texts).size;expect(table.size).toBe(distinct);
  for(let at=0;at<texts.length;at+=7)expect(table.at(ids[at]!)).toBe(texts[at]);
  expect(table.intern(texts[123]!)).toBe(ids[123]);
  expect(()=>table.at(distinct)).toThrow(RangeError);
  expect(table.residentBytes()).toBeLessThan(64+distinct*40+64*1024);
 }finally{table.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});

test("columnar rows come back deep-equal for every fact type and cost nine bytes a row",()=>{
 const directory=scratch(),table=createPagedStringTableV1({file:join(directory,"s.bin")}),rows=createColumnarRowsV1(table,{capacity:2});
 try{
  const input=[{kind:"lstat",path:"/a",fact:"directory"},{kind:"exists",path:"/a/b",fact:true},{kind:"readdir",path:"/a",fact:["x","y"]},{kind:"file",path:"/a/b",fact:{size:1,mtimeMs:2.5,sha256:"ab"}},{kind:"global",path:'["owner-registry","/r",["row","@w/x"]]',fact:"9eeb"},{kind:"exists",path:"/a/c",fact:false},{kind:"lstat",path:"/a",fact:"directory"}];
  for(const row of input)rows.push(row);
  expect([...rows]).toEqual(input);
  expect(rows.length).toBe(input.length);expect(rows.residentBytes()).toBeLessThan(9*4+64);
  expect(distinctPathIdsV1(rows).length).toBe(4);
  expect(()=>rows.rowAt(99)).toThrow(RangeError);
 }finally{table.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});

test("a killed worker resumes: the spill reopens with every finished owner and drops a torn tail",()=>{
 const directory=scratch(),file=join(directory,"nodes.seg");
 try{
  const first=openOwnerSpillV1({file});
  const value=(at:number)=>({name:"@w/p"+at,root:"p"+at,targets:{build:{executor:"x",inputs:Array.from({length:at%5},(_,k)=>"/in/"+k)}}});
  for(let at=0;at<50;at++)first.spill("@w/p"+at,value(at));
  first.spill("@w/p3",{replaced:true});
  first.close();
  const size=statSync(file).size;appendFileSync(file,Buffer.from([0x4f,0x53,0x50,0x31,0,0,0,200,1,2,3]));
  const second=openOwnerSpillV1({file});
  expect(second.size).toBe(50);expect(second.take("@w/p3")).toEqual({replaced:true});expect(second.take("@w/p4")).toEqual(value(4));
  expect(second.take("@w/missing")).toBeUndefined();
  expect(statSync(file).size).toBe(size);
  second.spill("@w/p60",value(60));second.close();
  const third=openOwnerSpillV1({file});expect(third.size).toBe(51);expect(third.take("@w/p60")).toEqual(value(60));
  third.close();
  const bytes=readFileSync(file);bytes[bytes.length-1]^=0xff;writeFileSync(file,bytes);
  const fourth=openOwnerSpillV1({file});expect(fourth.size).toBe(50);expect(fourth.has("@w/p60")).toBe(false);fourth.close({remove:true});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the spill index stays flat: 2000 spilled owners hold about 100 bytes each while the owners themselves live on disk",()=>{
 const directory=scratch(),file=join(directory,"nodes.seg"),spill=openOwnerSpillV1({file});
 try{
  Bun.gc(true);const before=process.memoryUsage().heapUsed;
  for(let at=0;at<2000;at++)spill.spill("@w/p"+at,{name:"@w/p"+at,targets:Object.fromEntries(Array.from({length:12},(_,t)=>["t"+t,{inputs:Array.from({length:200},(_,k)=>"/some/long/path/"+at+"/"+k)}]))});
  Bun.gc(true);const grown=process.memoryUsage().heapUsed-before;
  expect(spill.size).toBe(2000);expect(spill.segmentBytes()).toBeGreaterThan(20_000_000);
  expect(grown,"resident heap after spilling 2000 owners of about 10 KB of JSON each").toBeLessThan(4_000_000);
  expect(spill.take("@w/p1999")!.name).toBe("@w/p1999");
 }finally{spill.close({remove:true});rmSync(directory,{recursive:true,force:true});}
});

test("the batch size equals the Python oracle and the vectors",()=>{
 const expected=oracle("oracle-batch.py",batch);
 batch.cases.forEach((item,at)=>{const got=sliceBatchSizeV1(item);expect(got,item.name).toBe(expected[at]);expect(got,item.name).toBe(item.expect);});
 expect(perOwnerPeakV1({previousMegabytes:300,sampleMegabytes:10})).toBe(270);expect(perOwnerPeakV1({previousMegabytes:10,sampleMegabytes:40})).toBe(40);
});

test("a columnar witness reads and serializes exactly like its plain witness",()=>{
 const directory=mkdtempSync(join(tmpdir(),"witness-")),table=createPagedStringTableV1({file:join(directory,"s.bin")});
 const base={paths:["/b"],tuples:["1:2"],typed:[["k","/b",null]],code:[],live:[],base:null};
 const plain={paths:["/a","/b","/c"],tuples:["9:9","!ENOENT","3:4"],typed:[["file","/a",{size:1,hash:"x"}],["dir","/b","text"],["gone","/c",undefined],["n","/a",0]],code:[["p\0a","r1"],["f\0b","r2"]],live:['{"kind":"k","path":"/a"}'],base};
 const columns=columnarWitnessV1({...plain,base:columnarWitnessV1({...base},table)},table);
 expect(JSON.stringify(columns)).toBe(JSON.stringify(plain));
 expect(columns.paths.length).toBe(3);expect(columns.paths.at(-1)).toBe("/c");expect(columns.typed.at(0)).toEqual(plain.typed[0]);expect(columns.typed.at(2)).toEqual(["gone","/c",undefined]);expect(columns.typed.at(3)).toEqual(["n","/a",0]);
 expect([...columns.code]).toEqual(plain.code);expect([...columns.live]).toEqual(plain.live);expect(columns.paths.at(3)).toBeUndefined();
 expect(columnarWitnessV1(columns,table)).toBe(columns);expect(columnarWitnessV1({paths:"x"},table)).toEqual({paths:"x"});
 table.close({remove:true});rmSync(directory,{recursive:true,force:true});
});

test("a spilled project node reads, spreads, serializes, assigns and deletes like the node it was",()=>{
 const lazy=createLazyProjectsV1(),projects:Record<string,any>={a:{root:"a",targets:{build:{n:1}}},b:{root:"b",targets:{}},c:{root:"c"}};
 const plain=JSON.stringify(projects);
 for(const name of Object.keys(projects))expect(lazy.release(projects,name)).toBe(true);
 expect(lazy.stats()).toMatchObject({spilled:3,materialized:0});
 expect(Object.keys(projects)).toEqual(["a","b","c"]);
 expect(JSON.stringify(projects)).toBe(plain);
 expect(lazy.stats().materialized).toBe(3);
 projects.a.targets.build.n=2;expect(projects.a.targets.build.n).toBe(2);
 expect({...projects}.b).toEqual({root:"b",targets:{}});
 const again=createLazyProjectsV1(),fresh:Record<string,any>={x:{root:"x"},y:{root:"y"}};
 again.release(fresh,"x");again.release(fresh,"y");fresh.x={root:"replaced"};delete fresh.y;
 expect(fresh).toEqual({x:{root:"replaced"}});expect(again.stats().materialized).toBe(0);
 expect(lazy.release({k:null} as any,"k")).toBe(false);
 lazy.close();again.close();
});
