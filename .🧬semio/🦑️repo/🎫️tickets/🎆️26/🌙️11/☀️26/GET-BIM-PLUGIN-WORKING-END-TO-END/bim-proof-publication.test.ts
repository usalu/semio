import { expect,test } from "bun:test";
import { mkdir,mkdtemp,readFile,readdir,rm,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { publishBimProofV1 } from "./bim-proof-publication.mjs";
test("proof publication is bounded by the active verification scope",async()=>{
 const base=await mkdtemp(join(import.meta.dirname,"🗑️generated","pp-")),path=join(base,"proof.json"),signal=new AbortController().signal;
 try{
  let active=true,checks=0;
  const verify=async()=>{expect(active).toBe(true);checks++;};
  const withdraw=await publishBimProofV1(path,Buffer.from("proof"),verify,signal);
  expect(checks).toBe(2);expect(await readFile(path,"utf8")).toBe("proof");expect(await readdir(base)).toEqual(["proof.json"]);
  await expect(publishBimProofV1(path,Buffer.from("replace"),verify,signal)).rejects.toThrow();
  expect(await readFile(path,"utf8")).toBe("proof");await withdraw();expect(await readdir(base)).toEqual([]);
  checks=0;await expect(publishBimProofV1(path,Buffer.from("bad"),async()=>{checks++;if(checks===2)throw Error("scope moved");},signal)).rejects.toThrow("scope moved");
  expect(await readdir(base)).toEqual([]);
  checks=0;await expect(publishBimProofV1(path,Buffer.from("proof"),async()=>{checks++;if(checks===2)await writeFile(path,"other");},signal)).rejects.toThrow("proof bytes changed");
  expect(await readdir(base)).toEqual([]);
  const cancelled=new AbortController();cancelled.abort();await expect(publishBimProofV1(path,Buffer.from("bad"),verify,cancelled.signal)).rejects.toThrow();
  expect(await readdir(base)).toEqual([]);active=false;
 }finally{await rm(base,{recursive:true,force:true});}
});
