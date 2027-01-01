/** 🧬️ Law: a landing that writes a file built into the native program says so before its gates, in both languages, with the file; what is not built is not named.
 * @see ../../🧬️native/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import policy from "../../🔣️.json" with {type:"json"};
import reinstall from "../../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
import {landCheckoutV1,type LandPolicyV1} from "../../🟦️.ts";
import {runLandCliV1} from "../../⌨️command/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=(run:(root:string)=>void|Promise<void>)=>async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-land-native-"));
 try{for(const [path,text] of Object.entries(fixture.tree)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}await run(root);}
 finally{rmSync(root,{recursive:true,force:true});}
};

test("the independent oracle agrees with the fixture",()=>{
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.cases)test(row.name,scratch(async root=>{
 const {landNativeBuiltV1,landNativeViewV1}=await import("../../🧬️native/🟦️.ts");
 const staged=row.staged as Record<string,string>,entries=row.changed.map(path=>({path,op:"write" as const}));
 const view=landNativeViewV1(root,entries,new Map(Object.entries(staged).map(([path,text])=>[path,new TextEncoder().encode(text)])));
 expect(landNativeBuiltV1(root,row.changed,view,fixture.rules)).toEqual([...row.built].sort());
}));

test("the warning names the files in both languages and shortens a long list",async()=>{
 const {landNativeNoticeV1}=await import("../../🧬️native/🟦️.ts");
 expect(landNativeNoticeV1("en",[])).toBeUndefined();
 expect(landNativeNoticeV1("en",["a.rs"])).toContain("The installed repo is out of date afterwards.");
 expect(landNativeNoticeV1("de",["a.rs"])).toContain("Die installierte repo ist danach veraltet.");
 expect(landNativeNoticeV1("de",["a","b","c"],2)).toContain("a, b +1");
});

test("the closure of the real policy starts at the repo command line crate",async()=>{
 const {landNativeCratesV1}=await import("../../🧬️native/🟦️.ts");
 expect(landNativeCratesV1(path=>path.endsWith("⌨️cli/📦️packages/🦀️rust/Cargo.toml")?"[package]\n":undefined).map(row=>row.scope.split("/").at(-1))).toEqual(["⌨️cli"]);
});

test("repo land says it before the first gate runs",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-land-native-cli-")),root=join(scratch,"live"),stage=join(scratch,"stage"),said:string[]=[];
 const write=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
 const source=join(dirname(dirname(dirname(reinstall.closureManifest))),"🦀️.rs").split("\\").join("/");
 try{
  mkdirSync(join(root,"locks"),{recursive:true});
  for(const [path,text] of Object.entries({"tsconfig.json":"{}","package.json":"{}","Cargo.toml":`[workspace]\nmembers = [${JSON.stringify(dirname(reinstall.closureManifest))}]\nresolver = "2"\n`,"landings.md":"# landings\n",[reinstall.closureManifest]:"[package]\nname=\"cli\"\nversion=\"0.0.0\"\n[lib]\npath = \"../../🦀️.rs\"\n",[source]:"pub fn a(){}\n"}))write(join(root,path),text);
  const limits={...policy,areas:[{prefix:"🧰️framework",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["🧰️framework"],rustRoots:[],rootFiles:["tsconfig.json","package.json","Cargo.toml"],links:[],inputs:[],mirrors:{}},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
  landCheckoutV1(root,stage,[source],{lane:"T1",title:"Test landing"},root,limits);
  write(join(stage,"tree",source),"pub fn a(){let _=1;}\n");
  const run={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>{said.push("rust gate");return {passed:true,lines:[]};},cacheDirectory:join(scratch,"cache"),claims:{directories:{write:join(scratch,"claims"),read:[join(scratch,"claims")]},agent:"T1"}};
  const output:string[]=[];const status=await runLandCliV1(root,["check",stage,"--language","en","--lane","T1","--title","Test landing","--outage"],{[limits.overlay.variable]:join(scratch,"base")},line=>{output.push(line);},{notice:line=>{said.push(line);},run,policy:limits,directory:scratch});
  if(!said.includes("rust gate"))throw Error(JSON.stringify({status,output,said}));
  const at=said.findIndex(line=>line.includes("built into the native repo program"));
  expect(said[at]).toContain(source);
  const start=said.findIndex(line=>line.startsWith("Checking native source closure")),done=said.findIndex(line=>line.startsWith("Native source closure check finished"));expect(start).toBeGreaterThanOrEqual(0);expect(done).toBeGreaterThan(start);expect(at).toBeGreaterThan(done);
  expect(said.indexOf("rust gate")).toBeGreaterThan(at);
  expect(said.slice(0,at).filter(line=>/passed|FAILED|skipped/u.test(line))).toEqual([]);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},60_000);
