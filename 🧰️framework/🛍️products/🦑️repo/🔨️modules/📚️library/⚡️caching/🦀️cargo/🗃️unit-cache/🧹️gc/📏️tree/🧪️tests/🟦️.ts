/** 🧷️ Tests for the removal guard of the Cargo collectors: every case of the language-agnostic JSON fixture is replayed against a throwaway directory, and both languages exist for every refusal. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,isAbsolute,join,resolve} from "node:path";
import {assertCargoGcRemovalV1,cargoGcRefusalTextV1,cargoGcRefusalV1,removeCargoGcTreeV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

type Case=(typeof fixture.cases)[number];

function build(base:string,layout:Case["layout"]):Readonly<{root:string;path:string;outside:string}>{
 const outside=join(base,"outside-source");mkdirSync(outside,{recursive:true});writeFileSync(join(outside,"tracked.rs"),"fn main(){}");
 if(layout.worktree)mkdirSync(join(base,".git"),{recursive:true});
 const at=(relative:string)=>isAbsolute(relative)?relative:resolve(base,relative);
 const root=at(layout.root===""?".":layout.root),path=at(layout.path);
 mkdirSync(root,{recursive:true});
 if(layout.create==="file"){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,"x");}
 else if(layout.create==="dir")mkdirSync(path,{recursive:true});
 else if(layout.create==="link-to-outside"){mkdirSync(dirname(path),{recursive:true});symlinkSync(outside,path);}
 else if(layout.create==="link-parent-outside"){symlinkSync(outside,dirname(path));mkdirSync(path);}
 if(layout.create==="dir"&&layout.root==="absent")rmSync(root,{recursive:true,force:true});
 return{root,path,outside};
}

for(const entry of fixture.cases)test(entry.name,async()=>{
 const base=mkdtempSync(join(realpathSync(tmpdir()),"gc-tree-"));
 try{
  const {root,path,outside}=build(base,entry.layout);
  expect(cargoGcRefusalV1(path,root)??null).toBe(entry.expect.refusal);
  if(entry.expect.refusal===null)await removeCargoGcTreeV1(path,{},root);
  else{
   await expect(removeCargoGcTreeV1(path,{},root)).rejects.toThrow(cargoGcRefusalTextV1(entry.expect.refusal as "outside","en",path,root));
   expect(()=>assertCargoGcRemovalV1(path,root)).toThrow(cargoGcRefusalTextV1(entry.expect.refusal as "outside","de",path,root));
  }
  expect(existsSync(path)).toBe(entry.expect.exists);
  expect(existsSync(join(outside,"tracked.rs"))).toBe(true);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("a refused removal never reaches the supplied remove port and an accepted one does",async()=>{
 const base=mkdtempSync(join(realpathSync(tmpdir()),"gc-tree-"));
 try{
  mkdirSync(join(base,".git"));mkdirSync(join(base,"src"));mkdirSync(join(base,".cache","x"),{recursive:true});
  const seen:string[]=[],control={remove:async(path:string)=>{seen.push(path);}};
  await expect(removeCargoGcTreeV1(join(base,"src"),control,base)).rejects.toThrow();
  await removeCargoGcTreeV1(join(base,".cache","x"),control,base);
  expect(seen).toEqual([join(base,".cache","x")]);
 }finally{rmSync(base,{recursive:true,force:true});}
});

test("every refusal reason has a distinct English and German message with its placeholders",()=>{
 for(const reason of Object.keys(schema.definitions.Messages.const) as Array<"outside"|"root"|"worktree"|"unverifiable">){
  const en=cargoGcRefusalTextV1(reason,"en","/p","/r"),de=cargoGcRefusalTextV1(reason,"de","/p","/r");
  expect(en).not.toBe(de);expect(en).toContain("/p");expect(de).toContain("/p");expect(en.includes("{")||de.includes("{")).toBe(false);
 }
});
