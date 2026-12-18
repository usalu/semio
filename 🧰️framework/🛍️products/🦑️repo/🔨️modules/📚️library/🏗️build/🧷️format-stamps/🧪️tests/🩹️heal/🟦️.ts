/** 🩹️ Tests for the self-heal of a dangling dependency store link. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {spawnSync} from "node:child_process";
import fixture from "./🔣️.json";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {danglingDependencyStoreOfV1,exitIfStaleImplementationV1,formatStampProtocolV1,healDanglingDependencyStoreV1} from "../../🟨️.mjs";
import {runWithStaleReexecV1} from "../../🔄️reexec/🟨️.mjs";

const protocol=formatStampProtocolV1(),scratches:string[]=[],languages=["en","de"],noSleep=()=>{};
const scratch=()=>{const path=realpathSync(mkdtempSync(join(tmpdir(),"hl-")));scratches.push(path);return path;};
afterAll(()=>{for(const path of scratches)rmSync(path,{recursive:true,force:true});});
const link=(target:string,path:string)=>symlinkSync(target,path,"junction");
const build=(root:string,row:{link:string;target:string;targetExists:boolean})=>{
 const path=join(root,row.link),target=join(root,row.target);
 mkdirSync(dirname(path),{recursive:true});if(row.targetExists)mkdirSync(target,{recursive:true});else mkdirSync(dirname(target),{recursive:true});
 link(target,path);return {path,target,facts:{package:"@iarna/toml",link:path,target}};
};
const entries=(path:string)=>readdirSync(dirname(path)).sort();

test("the status of every vector equals the independent oracle and only a dangling generation link is removed",()=>{
 const python=testPythonV1();
 const expected=JSON.parse(spawnSync(python!,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout) as string[];
 expect(expected).toEqual(fixture.cases.map(row=>row.status));
 const actual=fixture.cases.map(row=>{
  const root=scratch(),{path,target,facts}=build(root,row),before=entries(path);
  const result=healDanglingDependencyStoreV1(facts,{languages,sleepSync:noSleep});
  if(result.status==="removed"){expect(existsSync(path)||(()=>{try{lstatSync(path);return true;}catch{return false;}})()).toBe(false);expect(entries(path)).toEqual(before.filter(name=>name!==path.split("/").pop()));}
  else{expect(readlinkSync(path)).toBe(target);expect(entries(path)).toEqual(before);}
  expect(result.message!=="").toBe(result.status==="removed");
  return result.status;
 });
 expect(actual).toEqual(expected);
});

test("a store the link names is never touched: the attached generation of a sibling link stays",()=>{
 const root=scratch(),live=join(root,".cache","b","d","m","j","live","w","0","node_modules");mkdirSync(live,{recursive:true});
 const {facts,path}=build(root,{link:"a/node_modules",target:".cache/b/d/m/j/gone/w/0/node_modules",targetExists:false});
 expect(healDanglingDependencyStoreV1(facts,{languages,sleepSync:noSleep}).status).toBe("removed");
 expect(existsSync(live)).toBe(true);expect(existsSync(join(root,".cache","b","d","m","j"))).toBe(true);
 expect(()=>lstatSync(path)).toThrow();
});

test("a link a peer republished during the settle time is left alone",()=>{
 const root=scratch(),{facts,path}=build(root,{link:"a/node_modules",target:".cache/b/d/m/j/gone/w/0/node_modules",targetExists:false});
 const good=join(root,".cache","b","d","m","j","new","w","0","node_modules");
 const result=healDanglingDependencyStoreV1(facts,{languages,sleepSync:()=>{mkdirSync(good,{recursive:true});rmSync(path);link(good,path);}});
 expect(result.status).toBe("healthy");expect(readlinkSync(path)).toBe(good);expect(entries(path)).toEqual(["node_modules"]);
});

test("a link a peer published between the claim and the removal survives and a replaced link is put back",()=>{
 const root=scratch(),{facts,path}=build(root,{link:"a/node_modules",target:".cache/b/d/m/j/gone/w/0/node_modules",targetExists:false});
 const good=join(root,".cache","b","d","m","j","new","w","0","node_modules");mkdirSync(good,{recursive:true});
 const result=healDanglingDependencyStoreV1(facts,{languages,sleepSync:noSleep,rename:(from,to)=>{renameSync(from,to);link(good,from);}});
 expect(result.status).toBe("removed");expect(readlinkSync(path)).toBe(good);expect(entries(path)).toEqual(["node_modules"]);
 const second=scratch(),other=build(second,{link:"a/node_modules",target:".cache/b/d/m/j/gone/w/0/node_modules",targetExists:false}),healthy=join(second,".cache","b","d","m","j","new","w","1","node_modules");mkdirSync(healthy,{recursive:true});
 const replaced=healDanglingDependencyStoreV1(other.facts,{languages,sleepSync:noSleep,rename:(from,to)=>{renameSync(from,to);rmSync(to);link(healthy,to);}});
 expect(replaced.status).toBe("healthy");expect(entries(other.path)).toEqual(["node_modules"]);
});

test("the outermost command heals the link once, restarts and names the removal in both languages",async()=>{
 const root=scratch(),{facts,path,target}=build(root,{link:"app/node_modules",target:".cache/b/d/m/j/gone/w/125/node_modules",targetExists:false});
 const failure=Object.assign(new Error("Cannot find package '@iarna/toml' from '"+join(root,"app","file.mjs")+"'"),{name:"ResolveMessage"});
 expect(danglingDependencyStoreOfV1(failure)?.target).toBe(target);
 const launches:{args:string[]}[]=[],written:string[]=[];
 const result=await runWithStaleReexecV1(async()=>{throw failure;},{environment:{},argv:["bun","/repo/script.ts","dependencies","ensure"],execPath:"bun",execArgv:[],outermost:true,sleep:async()=>{},write:text=>{written.push(text);},launch:async options=>{launches.push(options);return 0;}});
 expect(result.status).toBe("reexecuted");expect(launches).toHaveLength(1);expect(()=>lstatSync(path)).toThrow();
 expect(written.join("")).toContain(facts.link);expect(written.join("")).toContain(target);
 expect(written.join("").split("\n").filter(line=>line.includes(facts.link)).length).toBe(2);
});

test("a nested captured command ends with the restart code after the heal and keeps the fail-fast code for a foreign link",()=>{
 const root=scratch(),{path}=build(root,{link:"app/node_modules",target:".cache/b/d/m/j/gone/w/1/node_modules",targetExists:false});
 const failure=Object.assign(new Error("Cannot find package '@iarna/toml' from '"+join(root,"app","file.mjs")+"'"),{name:"ResolveMessage"});
 const exits:number[]=[],written:string[]=[];
 exitIfStaleImplementationV1(failure,{write:text=>{written.push(text);},exit:code=>{exits.push(code);},sleepSync:noSleep,environment:{SEMIO_LANGUAGE:"de"}});
 expect(exits).toEqual([protocol.exitCode]);expect(()=>lstatSync(path)).toThrow();expect(written.join("")).toContain("Neustart");
 const foreign=scratch(),other=build(foreign,{link:"app/node_modules",target:"elsewhere/node_modules",targetExists:false}),again:number[]=[];
 exitIfStaleImplementationV1(Object.assign(new Error("Cannot find package '@iarna/toml' from '"+join(foreign,"app","file.mjs")+"'"),{name:"ResolveMessage"}),{write:()=>{},exit:code=>{again.push(code);},sleepSync:noSleep,environment:{}});
 expect(again).toEqual([protocol.danglingStore.exitCode]);expect(readlinkSync(other.path)).toBe(other.target);
});

test("the heal text exists in both languages with the same placeholders",()=>{
 const placeholders=(language:string)=>[...String((protocol.texts as Record<string,Record<string,string>>)[language]!.danglingheal).matchAll(/\{([a-z]+)\}/gu)].map(match=>match[1]).sort();
 expect(placeholders("en")).toEqual(["link","package","target"]);expect(placeholders("de")).toEqual(placeholders("en"));
});
