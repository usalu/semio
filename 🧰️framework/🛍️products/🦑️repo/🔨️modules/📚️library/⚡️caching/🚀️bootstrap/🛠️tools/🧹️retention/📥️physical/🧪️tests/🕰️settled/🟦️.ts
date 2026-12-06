/** 🕰️ Contract: tooling witnesses are published atomically; the census ignores temp names, reads a published witness whole and treats one released meanwhile as gone. */
import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishedWitnessReadV1} from "../../🟦️.ts";

const read=async(path:string):Promise<Uint8Array>=>{try{return new Uint8Array(readFileSync(path));}catch(error){throw Object.assign(Error("absent"),{code:(error as NodeJS.ErrnoException).code});}};
const fresh=()=>mkdtempSync(join(tmpdir(),"witness-"));

test("A witness published by rename is read whole and its temp name never carries the final name",async()=>{
 const directory=fresh();
 try{
  const staged=join(directory,".a.tmp"),path=join(directory,"a.json");
  writeFileSync(staged,'{"version":1,"nonce":"a"}');
  expect(readdirSync(directory).filter(name=>name.endsWith(".json"))).toEqual([]);
  renameSync(staged,path);
  const read1=await publishedWitnessReadV1(path,read);
  expect((read1 as {row:{nonce:string}}).row.nonce).toBe("a");
  expect((read1 as {stamp:{nlink:bigint}}).stamp.nlink).toBe(1n);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("A witness released while the census runs vanishes instead of failing it",async()=>{
 const directory=fresh();
 try{expect(await publishedWitnessReadV1(join(directory,"gone.json"),read)).toBe("vanished");}finally{rmSync(directory,{recursive:true,force:true});}
});

test("A witness that is not valid JSON is refused, not silently accepted",async()=>{
 const directory=fresh(),path=join(directory,"b.json");
 try{writeFileSync(path,"{not json");await expect(publishedWitnessReadV1(path,read)).rejects.toThrow();}finally{rmSync(directory,{recursive:true,force:true});}
});
