/** 🗃️ Contract: a second ask for an unchanged source measures nothing, and a changed, added or removed file it rests on is measured again. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {sourceKlocV1} from "../../../../../📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {measureSourceKlocV1} from "../🔬️measure/🟦️.ts";
import graph from "./🔣️type-graph.json";
import ts from "typescript";
import {existsSync,readFileSync as read} from "node:fs";
import {dirname as folder,relative as from,resolve as to} from "node:path";
import {sourceLinesCacheV1} from "../🟦️.ts";

test("an unchanged source is answered from the cache across processes and a changed one is measured again",async()=>{
 const root=mkdtempSync(join(tmpdir(),"source-lines-")),capacity=join(root,"capacity"),source=join(root,"crate","src");
 try{
  mkdirSync(source,{recursive:true});
  writeFileSync(join(source,"lib.rs"),"mod part;\n".concat("\n".repeat(99)));writeFileSync(join(source,"part.rs"),"\n".repeat(50));
  let measured=0;
  const ask=async()=>{const lines=sourceLinesCacheV1(capacity,(entry,seen)=>{measured++;return measureSourceKlocV1(entry,seen);});const kloc=await lines.klocOf(join(source,"lib.rs"));await lines.save();return kloc;};
  expect(await ask()).toBe(0.15);
  expect(await sourceKlocV1(join(source,"lib.rs"))).toBe(0.15);
  expect(await ask()).toBe(0.15);
  expect(measured).toBe(1);
  writeFileSync(join(source,"part.rs"),"\n".repeat(70));
  expect(await ask()).toBe(0.17);
  rmSync(join(source,"part.rs"));
  await ask();
  expect(measured).toBe(3);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("asking for line counts pulls no part of the admission broker into a program",()=>{
 const seen=new Set<string>(),todo=[to(import.meta.dirname,graph.entry)];
 while(todo.length){
  const file=todo.pop()!;
  if(seen.has(file)||!existsSync(file))continue;
  seen.add(file);
  if(file.endsWith(".ts"))for(const found of ts.preProcessFile(read(file,"utf8"),true,true).importedFiles)if(found.fileName.startsWith("."))todo.push(to(folder(file),found.fileName));
 }
 const names=[...seen].map(file=>from(process.cwd(),file).replaceAll("\\","/"));
 for(const part of graph.reaches)expect(names.some(name=>name.endsWith(part)),part).toBe(true);
 for(const part of graph.never)expect(names.filter(name=>name.endsWith(part)),part).toEqual([]);
});
