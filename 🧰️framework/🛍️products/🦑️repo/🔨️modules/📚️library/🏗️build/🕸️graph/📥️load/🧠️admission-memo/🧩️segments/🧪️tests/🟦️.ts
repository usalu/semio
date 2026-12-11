/** 🧩️ Contract: a periodic partial publication appends only the owners new since the last one as a small segment, a later read seeds every owner of all segments, and a complete memo compacts the segments away.
 * @see ../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readdirSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createPartialSegmentWriterV1,seedPartialSegmentsV1} from "../🟦️.ts";
const format="f".repeat(64),scope="a".repeat(64),row=(path:string,version:number)=>({kind:"file",path,fact:{version}});
const entry=(name:string,version:number)=>({suffix:name+"\0[[],[]]",facts:{closure:name},rows:[row("/w/"+name+"/project.json",version)]});
test("each append writes only the new owners, a seed reads all segments, compaction removes them",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-"));
 try{
  const writer=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  expect(await writer.append([])).toEqual({fresh:0,owners:0,published:undefined});
  const first=await writer.append([entry("a",1),entry("b",2)]);
  expect(first).toEqual({fresh:2,owners:2,published:true});
  const second=await writer.append([entry("a",1),entry("b",2),entry("c",3)]);
  expect(second).toEqual({fresh:1,owners:3,published:true});
  expect(await writer.append([entry("a",1),entry("c",3)])).toEqual({fresh:0,owners:3,published:undefined});
  const files=readdirSync(directory).sort();
  expect(files).toEqual([scope+".partial.000000.json",scope+".partial.000001.json"]);
  const suffixesOf=(file:string)=>JSON.parse(readFileSync(join(directory,file),"utf8")).owners.map((owner:{suffix:string})=>owner.suffix).sort();
  expect(suffixesOf(files[0]!)).toEqual(["a\0[[],[]]","b\0[[],[]]"]);
  expect(suffixesOf(files[1]!)).toEqual(["c\0[[],[]]"]);
  expect(JSON.parse(readFileSync(join(directory,files[1]!),"utf8")).partial).toBe(true);
  const seeded:string[]=[];
  const result=await seedPartialSegmentsV1({directory,format,known:new Set(["b\0[[],[]]"]),seed:suffix=>seeded.push(suffix)});
  expect(result).toEqual({segments:2,owners:2});expect(seeded.sort()).toEqual(["a\0[[],[]]","c\0[[],[]]"]);
  const another=createPartialSegmentWriterV1({directory,scope,format,maximumBytes:1<<20});
  expect((await another.append([entry("d",4)])).published).toBe(true);
  expect(existsSync(join(directory,scope+".partial.000002.json"))).toBe(true);
  expect(await another.compact()).toBe(3);expect(readdirSync(directory)).toEqual([]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("a segment of another format or one that cannot be written is never seeded or thrown",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"segments-"));
 try{
  await createPartialSegmentWriterV1({directory,scope,format:"e".repeat(64),maximumBytes:1<<20}).append([entry("a",1)]);
  const seeded:string[]=[];
  expect(await seedPartialSegmentsV1({directory,format,known:new Set(),seed:suffix=>seeded.push(suffix)})).toEqual({segments:0,owners:0});
  const broken=await createPartialSegmentWriterV1({directory:"/dev/null/never",scope,format,maximumBytes:1<<20}).append([entry("a",1)]);
  expect(broken.published).toBeUndefined();expect(typeof broken.error==="string"||broken.published===undefined).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
