import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {spoolBoundV1,spoolDirectoryV1,spoolLengthV1} from "../🟦️.ts";

const fleet=schema.definitions.Policy.const;

test("the spool directory is the declared state and spool layout of the cache root, the length counts the queued jobs only and a missing directory is empty",()=>{
 const root=mkdtempSync(join(tmpdir(),"spool-size-"));
 try{
  expect(spoolDirectoryV1(root)).toBe(join(root,fleet.layout.state,fleet.layout.spool));
  expect(spoolLengthV1(root)).toBe(0);
  mkdirSync(spoolDirectoryV1(root),{recursive:true});
  for(const name of ["a.json","b.json",".c.tmp","d.txt"])writeFileSync(join(spoolDirectoryV1(root),name),"");
  expect(spoolLengthV1(root)).toBe(2);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the bound stays between the declared minimum and maximum and does not move inside its time to live",()=>{
 const root=mkdtempSync(join(tmpdir(),"spool-bound-"));
 try{
  const bound=spoolBoundV1(root);
  expect(bound).toBeGreaterThanOrEqual(fleet.spool.minimumEntries);
  expect(bound).toBeLessThanOrEqual(fleet.spool.maximumEntries);
  expect(spoolBoundV1(root)).toBe(bound);
  expect(spoolBoundV1(join(root,"absent"))).toBe(fleet.spool.minimumEntries);
 }finally{rmSync(root,{recursive:true,force:true});}
});

/** 🔒️ The spool bound reads the free room through the platform storage contract (`nativeStatfsSyncV1`), not through a bare `statfs`: the cache root may lie on an owned image volume whose room only the contract measures, on every platform. The test walks the parsed import graph (not the import lines) and requires that no module of the closure is the uploader, so a status reader never loads it. */
const graph=(entry:string):Set<string>=>{
 const seen=new Set<string>(),scanner=new Bun.Transpiler({loader:"ts"}),queue=[entry];
 for(let file=queue.pop();file!==undefined;file=queue.pop()){
  if(seen.has(file))continue;seen.add(file);
  for(const row of scanner.scan(readFileSync(file,"utf8")).imports){
   if(!row.path.startsWith(".")||row.path.endsWith(".json"))continue;
   queue.push(join(dirname(file),row.path));
  }
 }
 return seen;
};
test("the import graph of the module never reaches the uploader, so a status reader never loads it, and its direct imports are the file system, the path module, its schema and the platform statfs contract",()=>{
 const entry=join(import.meta.dir,"..","🟦️.ts"),scanner=new Bun.Transpiler({loader:"ts"}),direct=scanner.scan(readFileSync(entry,"utf8")).imports.map(row=>row.path);
 expect(direct.filter(path=>!path.endsWith("🌐️platform/📋️contract/🟦️.ts")).sort()).toEqual(["../🧬️schema/🔣️.json","node:fs","node:path"]);
 expect(direct.filter(path=>path.endsWith("🌐️platform/📋️contract/🟦️.ts")).length).toBe(1);
 const closure=[...graph(entry)];
 expect(closure.length).toBeGreaterThan(1);
 expect(closure.filter(file=>file.includes("📤️uploader")),"no module of the closure is the uploader").toEqual([]);
});
