/** 👁️ Plays the language-agnostic event vectors of the replica watcher (`🧫️fixtures/🔣️.json`) against the TypeScript watch set; the Rust backends play the same file, so both must deliver the same paths and never the generated trees.
 * @see ../🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,realpathSync,renameSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {openWatchSetV1,watchLayoutV1} from "../../../../../../../🔨️modules/📁️filesystem/👁️watch-policy/🌳️roots/🟦️.ts";

setDefaultTimeout(60_000);
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sleep=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));

test("the fixture follows its schema",()=>{
 const check=new Ajv({strict:false}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"watcher-")));scratch.push(root);
 const at=(path:string):string=>join(root,...path.split("/"));
 for(const directory of row.dirs)mkdirSync(at(directory),{recursive:true});
 const seen:string[]=[],errors:unknown[]=[];
 const set=openWatchSetV1({root,layout:watchLayoutV1("replica",fixture.expanded),listener:(_kind,path)=>{seen.push(path);},onError:error=>errors.push(error)});
 try{
  await sleep(300);
  for(const op of row.ops as {do:string;path?:string;to?:string;text?:string;ms?:number}[]){
   if(op.do==="mkdir")mkdirSync(at(op.path!),{recursive:true});
   else if(op.do==="write"){mkdirSync(dirname(at(op.path!)),{recursive:true});writeFileSync(at(op.path!),op.text??"1");}
   else if(op.do==="remove")rmSync(at(op.path!));
   else if(op.do==="rename")renameSync(at(op.path!),at(op.to!));
   else if(op.do==="symlink")symlinkSync(op.text!,at(op.path!));
   else await sleep(op.ms!);
  }
  const end=Date.now()+10_000;
  while(Date.now()<end&&!row.seen.every(path=>seen.includes(path)))await sleep(25);
  await sleep(300);
  for(const path of row.seen)expect(seen,path).toContain(path);
  for(const prefix of row.never)expect(seen.filter(path=>path.startsWith(prefix)),prefix).toEqual([]);
  expect(errors).toEqual([]);
 }finally{set.close();}
});
