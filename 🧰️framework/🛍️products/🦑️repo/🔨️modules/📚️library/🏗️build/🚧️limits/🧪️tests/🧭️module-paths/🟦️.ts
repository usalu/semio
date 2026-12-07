import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {limitsCheckV1,limitsFormatV1,limitsRefusalsV1,validateLimitsReportV1} from "../../🟦️.ts";
import {lockCheckV1} from "../../🔒️lock/🟦️.ts";
import {moduleMountsV1,modulePathFindingsV1,moduleScopeV1} from "../../🧭️module-paths/🟦️.ts";

type Files=Readonly<Record<string,string|null>>;
type Case=Readonly<{name:string;files:Files;written:readonly string[];removed:readonly string[];expected:readonly (readonly [string,number,string])[];rustc?:string}>;
type World=Readonly<{name:string;patch:Files;manifests:readonly string[];expected:readonly (readonly [string,string])[]}>;
const oracle=(mode:string,cases:unknown):unknown[]=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-consistency-py-"));
 try{
  writeFileSync(join(directory,"cases.json"),JSON.stringify(cases));
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),mode,join(directory,"cases.json")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  return JSON.parse(run.stdout);
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const scratch=(files:Files,run:(directory:string)=>void)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-consistency-"));
 try{
  for(const [file,text] of Object.entries(files)){if(text===null)continue;mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);}
  run(directory);
 }finally{rmSync(directory,{recursive:true,force:true});}
};
const modules=fixture.modules as unknown as readonly Case[];
const worlds=fixture.workspace.worlds as unknown as readonly World[];
const merged=(world:World):Files=>({...fixture.workspace.base,...world.patch});
const findings=(directory:string,one:Case)=>modulePathFindingsV1(directory,moduleScopeV1(directory,one.written,one.removed));
const rows=(list:readonly {code:string;item:string}[])=>list.map(one=>[one.code,one.item]).sort((a,b)=>a.join()<b.join()?-1:1);

test("every mount world names exactly the declared missing files, as an independent recomputation does",()=>{
 const expected=oracle("modules",modules.map(one=>({files:one.files,written:one.written,removed:one.removed})));
 modules.forEach((one,at)=>scratch(one.files,directory=>{
  const observed=findings(directory,one).map(row=>[row.file,row.line,row.item]);
  expect(observed,one.name).toEqual(one.expected as never);
  expect(observed,one.name).toEqual(expected[at] as never);
 }));
});

test("the mounts the check judges agree with rustc: the files it cannot find are the ones this check names",()=>{
 const probe=spawnSync("rustc",["--version"],{encoding:"utf8"});
 if(probe.status!==0)return;
 for(const one of modules.filter(row=>row.rustc!==undefined))scratch(one.files,directory=>{
  const run=spawnSync("rustc",["--edition","2021","--crate-type","lib","--emit=metadata","-o",join(directory,"out.rmeta"),join(directory,one.rustc!)],{cwd:process.cwd(),encoding:"utf8"});
  if(run.stderr.includes("rustup could not choose"))return;
  const base=basename(directory),compiler=[...run.stderr.matchAll(/couldn't find file `([^`]+)`/gu)].map(match=>match[1]!.slice(match[1]!.indexOf(base)+base.length+1)).sort();
  const named=findings(directory,one).map(row=>row.detail.target!.split(" | "));
  expect(named.length,one.name).toBe(compiler.length);
  expect(named.map(candidates=>candidates.find(path=>compiler.includes(path))!==undefined),one.name).toEqual(named.map(()=>true));
 });
});

test("the mount scanner keeps the inline modules and ignores what is no item",()=>{
 expect(moduleMountsV1('mod a {\n #[path = "x.rs"]\n mod b;\n}\n#[path = "y.rs"] pub(in crate) mod c;\nfn f() { let r = "#[path = \\"z.rs\\"] mod z;"; }\n')).toEqual([{module:"b",path:"x.rs",line:2,inline:["a"]},{module:"c",path:"y.rs",line:5,inline:[]}] as never);
});

test("every workspace world names exactly the declared Cargo findings, as an independent recomputation does",()=>{
 const expected=oracle("workspaces",worlds.map(world=>({files:Object.fromEntries(Object.entries(merged(world)).filter(([,text])=>text!==null)),manifests:world.manifests})));
 worlds.forEach((world,at)=>scratch(merged(world),directory=>{
  const observed=rows(lockCheckV1(directory,world.manifests)),declared=[...world.expected].sort((a,b)=>a.join()<b.join()?-1:1);
  expect(observed,world.name).toEqual(declared as never);
  expect(observed,world.name).toEqual(expected[at] as never);
 }));
});

test("a landing refuses the module and member findings that a build refuses and only warns about the rest, in both languages",()=>{
 const moved=modules.find(one=>one.removed.length>0)!;
 scratch(moved.files,directory=>{
  const report=limitsCheckV1(directory,moved.written,{contract:null,telemetry:join(directory,"none"),removed:moved.removed,debug:false});
  expect(validateLimitsReportV1(report)).toEqual([]);
  expect(limitsRefusalsV1(report).map(row=>[row.kind,row.code,row.file])).toEqual([["module","path-missing","k/src/lib.rs"]]);
  expect(limitsFormatV1(report,"en").join("\n")).toContain('OVER k/src/lib.rs:1: mod old is mounted with #[path = "moved/old.rs"] but none of k/src/moved/old.rs exists');
  expect(limitsFormatV1(report,"de").join("\n")).toContain('DARÜBER k/src/lib.rs:1: mod old ist mit #[path = "moved/old.rs"] eingehängt');
 });
 const world=worlds.find(one=>one.name.startsWith("a path dependency the lock does not know"))!;
 scratch(merged(world),directory=>{
  const report=limitsCheckV1(directory,world.manifests,{contract:null,telemetry:join(directory,"none"),debug:false});
  expect(rows(report.rows.map(row=>({code:(row as {code?:string}).code??"",item:(row as {item?:string}).item??""})))).toEqual([["dependency","b -> d"],["member","d"]] as never);
  expect(limitsRefusalsV1(report).map(row=>[row.kind,row.code,row.item])).toEqual([["lock","member","d"]]);
 });
 const twice=worlds.find(one=>one.name.startsWith("a member listed twice, once"))!;
 scratch(merged(twice),directory=>{
  const report=limitsCheckV1(directory,twice.manifests,{contract:null,telemetry:join(directory,"none"),debug:false});
  expect(limitsRefusalsV1(report).map(row=>row.code)).toEqual(["member-duplicate"]);
  expect(limitsFormatV1(report,"de").join("\n")).toContain("führt ./a mehrfach");
 });
});
