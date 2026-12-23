import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../\u{1F528}\uFE0Fmodules/\u{1F3C3}\uFE0Fprocess/\u{1F4E6}\uFE0Fpackages/\u{1F7E6}\uFE0Ftypescript/\u{1F9EA}\uFE0Ftesting/\u{1F9F0}\uFE0Ftoolchain/\u{1F7E6}\uFE0F.ts";
import {rustTestRegistrationV1} from "../\u{1F7E6}\uFE0F.ts";
import owners from "./orphans.json" with {type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1(),oracle=join(here,"..","\u{1F40D}\uFE0F.py");
const repository=(()=>{let directory=here;while(!Bun.file(join(directory,"MODULE.bazel")).size&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("the registration finder agrees with the independent Python model on a synthetic tree",()=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"tr-"))),put=(path:string,text:string)=>{mkdirSync(dirname(join(area,path)),{recursive:true});writeFileSync(join(area,path),text);};
 try{
  put("a/Cargo.toml",'[package]\nname="a"\n[lib]\npath="lib.rs"\n[[test]]\nname="t"\npath="\u{1F9EA}\uFE0Ftests/main.rs"\n');
  put("a/lib.rs","mod inner;\n#[path = \"renamed/x.rs\"]\nmod other;\n");
  put("a/inner.rs","mod deep;\n");put("a/inner/deep.rs","");
  put("a/renamed/x.rs","mod sibling;\n");put("a/renamed/sibling.rs","");
  put("a/\u{1F9EA}\uFE0Ftests/main.rs","mod reached;\ninclude!(\"included.rs\");\n");
  put("a/\u{1F9EA}\uFE0Ftests/reached.rs","mod nested;\n");put("a/\u{1F9EA}\uFE0Ftests/reached/nested.rs","");
  put("a/\u{1F9EA}\uFE0Ftests/included.rs","");
  put("a/\u{1F9EA}\uFE0Ftests/orphan.rs","fn orphan(){}");
  put("a/\u{1F9EA}\uFE0Ftests/reached/lost.rs","");
  put("a/\u{1F9EA}\uFE0Ftests/\u{1F9EB}\uFE0Ffixtures/data.rs","not a test");
  put("a/tests/auto.rs","mod helper;\n");put("a/tests/helper.rs","");
  put("b/node_modules/z/\u{1F9EA}\uFE0Ftests/skipped.rs","");
  put("o/\u{1F4CB}\uFE0Fproject.json",JSON.stringify({targets:{cases:{metadata:{semio:{testCaseOwners:["o/owned"]}}}}}));
  put("o/owned/\u{1F9EA}\uFE0Ftests/declared/\u{1F952}\uFE0F.feature","");put("o/owned/\u{1F9EA}\uFE0Ftests/declared/\u{1F980}\uFE0F.rs","");
  put("o/unowned/\u{1F9EA}\uFE0Ftests/undeclared/\u{1F952}\uFE0F.feature","");put("o/unowned/\u{1F9EA}\uFE0Ftests/undeclared/\u{1F980}\uFE0F.rs","");
  const found=rustTestRegistrationV1(area),model=JSON.parse(spawnSync(python!,["-I",oracle,area],{encoding:"utf8"}).stdout) as {candidates:number;orphans:string[]};
  expect(found.orphans).toEqual(["a/\u{1F9EA}\uFE0Ftests/orphan.rs","a/\u{1F9EA}\uFE0Ftests/reached/lost.rs","o/unowned/\u{1F9EA}\uFE0Ftests/undeclared/\u{1F980}\uFE0F.rs"]);
  expect({candidates:found.candidates,orphans:[...found.orphans]}).toEqual(model);
 }finally{rmSync(area,{recursive:true,force:true});}
});

test("no Rust test file is unreachable from a Cargo target; the owners list only shrinks and ends",()=>{
 const found=rustTestRegistrationV1(repository),listed=new Set(owners.orphans),current=new Set(found.orphans);
 const fresh=found.orphans.filter(path=>!listed.has(path)),repaired=owners.orphans.filter(path=>!current.has(path));
 expect(fresh,"new Rust test files that no Cargo target reaches: wire each into its crate (mod or [[test]]) or delete it").toEqual([]);
 expect(repaired,"these files are reachable or gone now: remove them from orphans.json").toEqual([]);
 expect(new Date().toISOString().slice(0,10)<=owners.expires||found.orphans.length===0,"orphans.json expired: wire or delete every listed orphan").toBe(true);
},240000);
