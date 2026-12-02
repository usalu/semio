/** 🚷️ Contract: the directories the root .gitignore ignores at any depth, the ticket path and the log files are never walked, never listed in a directory fact and never recorded as a row, so a file that appears, changes or vanishes there cannot enter a membership hash or restart a read of the owners. An independent Python walker and the `ignore` library over the root .gitignore answer the same fixture.
 * @see ../../🟨️.mjs
 * @see ../../../../👁️observation/📂️source-names/🟨️.mjs */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import ignore from "ignore";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {NEVER_INPUT_V1,ROSTER_RULES_V1,neverInputDirectoryV1} from "../../🟨️.mjs";
import {machineLocalRowV1,sourceTreeFilterV1} from "../../../../👁️observation/📂️source-names/🟨️.mjs";
import {directoryFactOfV1} from "../../../../👁️observation/🟨️.mjs";
import {walkFrontierV1} from "../../../🕰️generations/🌿️frontier-walk/🟨️.mjs";
import {readdir,lstat} from "node:fs/promises";

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1(),fixture=JSON.parse(readFileSync(join(here,"🔣️.json"),"utf8")) as {files:{path:string;walked:boolean;listed?:boolean}[]};
const schemaFile=join(here,"../../🧬️schema/🔣️.json"),gitignore=(()=>{for(let at=here;;at=dirname(at))if(existsSync(join(at,".gitignore")))return join(at,".gitignore");})();
const put=(root:string,path:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),"x");};
const ports=(root:string)=>({
 list:async(directory:string)=>{try{return(await readdir(join(root,directory),{withFileTypes:true})).map(entry=>({name:entry.name,kind:entry.isSymbolicLink()?"other" as const:entry.isDirectory()?"directory" as const:entry.isFile()?"file" as const:"other" as const}));}catch{return undefined;}},
 stat:async(path:string)=>{try{const status=await lstat(join(root,path));return{directory:status.isDirectory(),file:status.isFile(),mtimeMs:status.mtimeMs,ino:status.ino,mode:status.mode};}catch{return undefined;}},
 descend:(name:string,path:string,parent:string)=>ROSTER_RULES_V1.descends(name,path,parent),
 member:()=>true,
});
const tree=()=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"never-input-"));for(const row of fixture.files)put(root,row.path);return root;};

test("every declared directory name and prefix is ignored by the root .gitignore at any depth (the ignore library), so no source can live there",()=>{
 const reference=ignore().add(readFileSync(gitignore,"utf8"));
 for(const name of NEVER_INPUT_V1.directoryNames)expect(reference.ignores("a/b/"+name+"/c.ts"),name).toBe(true);
 for(const prefix of NEVER_INPUT_V1.directoryPrefixes)expect(reference.ignores("a/b/"+prefix+"-x/c.ts"),prefix).toBe(true);
 for(const infix of NEVER_INPUT_V1.fileInfixes)expect(reference.ignores("a/b/c"+infix),infix).toBe(true);
});

test("the roster never descends into a declared directory and walks every other one",()=>{
 for(const name of NEVER_INPUT_V1.directoryNames)expect(ROSTER_RULES_V1.descends(name,"a/"+name,"a"),name).toBe(false);
 for(const prefix of NEVER_INPUT_V1.directoryPrefixes)expect(ROSTER_RULES_V1.descends(prefix+"-1","a/"+prefix+"-1","a"),prefix).toBe(false);
 for(const name of["src","🎯️targets","tmp-notes","🎫️tickets","local-first","olden","retarget"])expect(ROSTER_RULES_V1.descends(name,"a/"+name,"a"),name).toBe(true);
 expect([neverInputDirectoryV1("target"),neverInputDirectoryV1(".tmp-1"),neverInputDirectoryV1("retarget"),neverInputDirectoryV1("🎫️tickets")]).toEqual([true,true,false,false]);
});

test("the walk of a tree equals the fixture and the independent Python walker",async()=>{
 const root=tree();
 try{
  const walked=(await walkFrontierV1(ports(root))).members.map(row=>row[0]).sort(),expected=fixture.files.filter(row=>row.walked).map(row=>row.path).sort();
  expect(walked).toEqual(expected);
  if(python){
   const answer=JSON.parse(Bun.spawnSync([python,"-I",join(here,"🐍️.py"),schemaFile,root]).stdout.toString()) as {members:string[]};
   expect(answer.members).toEqual(expected);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a file that appears, changes or vanishes in an ignored place changes no directory fact and records no row",()=>{
 const root=tree(),kinds=["readdir","readdirNames","directories"] as const,before=Object.fromEntries(["real","real/src",".🧬semio/🦑️repo/🎫️tickets/🎆️26/T"].flatMap(directory=>kinds.map(kind=>[kind+":"+directory,directoryFactOfV1(kind,join(root,directory))])));
 try{
  for(const path of["real/local/new.ts","real/🧾️runs/2/x.json","real/.tmp-43/y.ts","real/src/build.log","real/src/build.log.1"])put(root,path);
  rmSync(join(root,"real/old"),{recursive:true});mkdirSync(join(root,"real/target-new"));
  for(const key of Object.keys(before)){const [kind,directory]=[key.slice(0,key.indexOf(":")),key.slice(key.indexOf(":")+1)];expect(directoryFactOfV1(kind as (typeof kinds)[number],join(root,directory)),key).toBe(before[key]);}
  put(root,"real/src/b.ts");expect(directoryFactOfV1("readdir",join(root,"real/src"))).not.toBe(before["readdir:real/src"]);
  const ticket=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/T/run.log");
  expect(machineLocalRowV1("file",ticket)).toBe(true);expect(machineLocalRowV1("readdir",join(root,".🧬semio/🦑️repo/🎫️tickets"))).toBe(true);
  expect(machineLocalRowV1("file",join(root,"real/🔌️plugin/🎫️tickets/📋️project.json"))).toBe(false);expect(machineLocalRowV1("file",join(root,".🧬semio/🦑️repo/📋️config.toml"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the source tree filter drops a log file and an ignored directory and keeps a directory that only resembles one",()=>{
 const entries=[{name:"a.ts",dir:false},{name:"x.log",dir:false},{name:"x.log.1",dir:false},{name:"a.log.ts",dir:false},{name:"local",dir:true},{name:"local",dir:false},{name:"target-1",dir:true},{name:"retarget",dir:true},{name:"🎫️tickets",dir:true}];
 expect(sourceTreeFilterV1(entries,entry=>entry.name,entry=>entry.dir).map(entry=>entry.name+(entry.dir?"/":""))).toEqual(["a.ts","local","retarget/","🎫️tickets/"]);
});
