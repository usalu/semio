/** 🧹️ Contract: the partial segments of unfinished reads stay below the declared share of their volume, segments of another format and abandoned staging files go, the oldest first, and nothing of a scope a living read holds; the survivors equal an independent model.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {randomUUID} from "node:crypto";
import {existsSync,mkdtempSync,readdirSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {createPartialSegmentWriterV1,seedPartialSegmentsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),formats:Record<string,string>={current:"f".repeat(64),other:"e".repeat(64)};
type Row={name:string;scope:string;format:string;bytes:number;ageSeconds:number;staging?:boolean};
const sized=(row:Row,scope:string):string=>{
 const text=(pad:string)=>JSON.stringify({version:2,format:formats[row.format],scope,partial:true,pad});
 return text("x".repeat(row.bytes-text("").length));
};
const seed=(directory:string,capacityBytes:number)=>seedPartialSegmentsV1({directory,format:formats.current!,capacityBytes,known:new Set(),seed:()=>undefined});
const survivors=async(scenario:typeof vectors.scenarios[number]):Promise<string[]>=>{
 const directory=mkdtempSync(join(tmpdir(),"segment-bound-")),gone=Bun.spawn([process.execPath,"-e",""]);
 try{
  await gone.exited;
  const paths=new Map<string,string>();
  for(const [index,row] of (scenario.files as readonly Row[]).entries()){
   const scope=row.scope.repeat(64),path=join(directory,scope+".partial."+String(index).padStart(6,"0")+".json"+(row.staging?"."+randomUUID():"")),at=new Date(Date.now()-row.ageSeconds*1000);
   writeFileSync(path,sized(row,scope));utimesSync(path,at,at);expect(statSync(path).size).toBe(row.bytes);paths.set(row.name,path);
  }
  for(const holder of (scenario as {holders?:readonly {scope:string;alive:boolean}[]}).holders??[])writeFileSync(join(directory,holder.scope.repeat(64)+".holder."+(holder.alive?process.pid:gone.pid)+"."+randomUUID()),"");
  await seed(directory,vectors.capacityBytes);
  return [...paths].filter(([,path])=>existsSync(path)).map(([name])=>name).sort();
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test.skipIf(!python)("the files that survive a read equal the independent model for every scenario",async()=>{
 const child=Bun.spawn([python!,"-I",join(import.meta.dir,"🐍️.py")],{stdin:new TextEncoder().encode(JSON.stringify({vectors,schema:join(import.meta.dir,"../../🧬️schema/🔣️.json")})),stdout:"pipe"}),expected=JSON.parse(await new Response(child.stdout).text()) as {kept:string[][]};
 expect(expected.kept.length).toBe(vectors.scenarios.length);
 for(const [index,scenario] of vectors.scenarios.entries())expect(await survivors(scenario),scenario.id).toEqual(expected.kept[index]!);
});

test("a writing read keeps every segment it published, stops at the bound, and its segments become prunable once it lets go",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segment-writer-")),{capacityBytes,ownerBytes,appends}=vectors.writer,limit=capacityBytes/4;
 const segments=()=>readdirSync(directory).filter(name=>name.includes(".partial.")).sort(),total=()=>segments().reduce((sum,name)=>sum+statSync(join(directory,name)).size,0);
 try{
  const writer=createPartialSegmentWriterV1({directory,scope:"a".repeat(64),format:formats.current!,maximumBytes:1<<20,capacityBytes}),published:(boolean|undefined)[]=[],seen:string[]=[];
  for(let index=0;index<appends;index++){
   published.push((await writer.append([{suffix:"owner"+index,facts:{closure:"x".repeat(ownerBytes)},rows:[]}])).published);
   await seed(directory,capacityBytes);
   expect(seen.every(name=>segments().includes(name))).toBe(true);expect(total()).toBeLessThanOrEqual(limit);
   seen.splice(0,seen.length,...segments());
  }
  expect(published[0]).toBe(true);expect(published.at(-1)).toBe(false);
  await writer.release();
  expect(readdirSync(directory).filter(name=>name.includes(".holder."))).toEqual([]);
  await seed(directory,capacityBytes/2);
  expect(total()).toBeLessThanOrEqual(limit/2);expect(segments().length).toBeLessThan(seen.length);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
