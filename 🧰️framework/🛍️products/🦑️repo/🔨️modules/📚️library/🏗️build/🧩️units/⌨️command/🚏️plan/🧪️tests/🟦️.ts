import {expect, test} from "bun:test";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,realpathSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,relative,sep} from "node:path";
import {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import {planWitUnitsV1} from "../../../🕸️wit/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import unitSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import wire from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import tex from "./📓️tex.json" with {type:"json"};
import indexed from "./🔖️indexed.json" with {type:"json"};
import python from "./🐍️python.json" with {type:"json"};
import cpp from "./🛠️cpp.json" with {type:"json"};
import go from "./🐹️go.json" with {type:"json"};
import goOverlay from "./🐹️overlay.json" with {type:"json"};
import vectors from "../../../🧪️tests/🔣️.json" with {type:"json"};
import languages from "../../../🧪️tests/🌐️languages/🔣️.json" with {type:"json"};
import {planDotnetUnitsV1} from "../../../🔷️dotnet/🟦️.ts";
import {planPythonUnitsV1} from "../../../🐍️python/🟦️.ts";
import {planTexUnitsV1} from "../../../📓️tex/🟦️.ts";
import {applyGoOverlayV1,planGoUnitsV1} from "../../../🐹️go/🟦️.ts";
import {canonicalGoOverlayV1,runUnitsCommandV1,type UnitsCommandPortsV1} from "../../🟦️.ts";
import witRun from "./🏃️wit.json" with {type:"json"};
import witInventory from "./🏃️wit-inventory.json" with {type:"json"};
import {projectIndexedUnitSourcesV1} from "../../../📁️inventory/🟦️.ts";
import inventoryContract from "../../../📁️inventory/🔣️.json" with {type:"json"};
import {readCanonicalGoLayoutV1} from "../../../../../🔍️discovery/🐹️go-layout/🟦️.ts";
import {bazelUnitsV1,nxUnitTargetsV1,UNITS_BZL_V1,unitSpecsV1,type NxUnitTargetV1} from "../../../🏗️emit/🟦️.ts";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";

const binary=process.env.SEMIO_UNITS_TEST_REPO,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return realpathSync(directory);})();

test.skipIf(!binary||!artifacts)("public native WIT plans match the retained compiler and closed schema",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "uw-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  for(const [path,text] of Object.entries(fixture.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFileSync(join(source,".gitignore"),fixture.ignore+"\n");
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const files=Object.keys(fixture.files).filter(file=>!file.startsWith(fixture.ignore));
  const read=(name:string)=>readFileSync(join(source,name),"utf8");
  const oracle=readUnitGraphV1(planWitUnitsV1({files,read},{policy:readUnitsPolicyV1(policy),toolchain:"owned wit parser v1"}).graph);
  const check=new Ajv({strict:false}).compile({$ref:"#/definitions/Graph",definitions:unitSchema.definitions});
  expect(check(oracle)).toBe(true);
  const args=[binary!,"units","plan","--for=wit","--root",source];
  const result=Bun.spawnSync([...args,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-wit-plan.served");
  expect(result.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  expect(check(JSON.parse(result.stdout.toString()))).toBe(true);
  const german=Bun.spawnSync([...args,"--language=de"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(german.exitCode,german.stderr.toString()).toBe(0);
  const stats=fixture.stats;
  expect(german.stdout.toString()).toBe(`Kompilationseinheiten: ${stats.units}, Kanten: ${stats.edges}, Ebenen: ${stats.layers}\n`);
  for(const path of fixture.foreign){
   const request={version:1,language:"wit",files:[path]};
   expect(new Ajv({strict:true}).validate(wire,request)).toBe(true);
   const child=Bun.spawnSync([binary!,wire.definitions.Worker.const.argument],{cwd:source,env,stdin:Buffer.from(JSON.stringify(request)),stdout:"pipe",stderr:"pipe"});
   expect(child.exitCode).toBe(wire.definitions.Worker.const.unavailable);
   expect(child.stdout.toString()).toBe("");
  }
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary||!artifacts)("public native TeX plans retain recursive inputs, auxiliary edges and graph bytes",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ut-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  for(const [path,text] of Object.entries(tex.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const files=Object.keys(tex.files),read=(name:string)=>readFileSync(join(source,name),"utf8");
  const args=[binary!,"units","plan","--for=tex","--root",source];
  const result=Bun.spawnSync([...args,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-tex-plan.served");
  const returned=JSON.parse(result.stdout.toString()),toolchain=returned.units[0].toolchain.id;
  expect(toolchain).toBeTruthy();
  const oracle=readUnitGraphV1(planTexUnitsV1({files,read},{policy:readUnitsPolicyV1(policy),toolchain}));
  expect(new Ajv({strict:false}).validate({$ref:"#/definitions/Graph",definitions:unitSchema.definitions},returned)).toBe(true);
  expect(returned.units.find((row:{label:string})=>row.label===tex.scope).inputs).toEqual(tex.includes);
  expect(result.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  const stats=tex.stats,german=Bun.spawnSync([...args,"--language=de"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(german.exitCode,german.stderr.toString()).toBe(0);
  expect(german.stdout.toString()).toBe(`Kompilationseinheiten: ${stats.units}, Kanten: ${stats.edges}, Ebenen: ${stats.layers}\n`);
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

/** 📇️ Writes a closed test index using the same on-disk encoding Git reads. */
function writeFixtureIndex(source:string,staged:readonly string[]):void{
  const git=join(source,".git");
  mkdirSync(join(git,"objects"),{recursive:true});
  mkdirSync(join(git,"refs","heads"),{recursive:true});
  writeFileSync(join(git,"HEAD"),"ref: refs/heads/main\n");
  const paths=[...staged].sort(),header=Buffer.alloc(12);
  header.write("DIRC",0);header.writeUInt32BE(2,4);header.writeUInt32BE(paths.length,8);
  const entries=Buffer.concat([header,...paths.map(name=>{
   const path=Buffer.from(name),body=existsSync(join(source,name))?readFileSync(join(source,name)):Buffer.from("removed fixture");
   const entry=Buffer.alloc(Math.ceil((62+path.length+1)/8)*8);
   entry.writeUInt32BE(0o100644,24);entry.writeUInt32BE(body.length,36);
   createHash("sha1").update("blob "+body.length+"\0").update(body).digest().copy(entry,40);
   entry.writeUInt16BE(path.length,60);path.copy(entry,62);
   return entry;
  })]);
  writeFileSync(join(git,"index"),Buffer.concat([entries,createHash("sha1").update(entries).digest()]));
}

test.skipIf(!binary||!artifacts)("public native Go graph matches the retained planner and registered Go package listing",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ug-")),source=join(area,"source"),out=join(area,"out.json");
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",GOWORK:"off",GOTOOLCHAIN:"local",GOPROXY:"off"};
 const invoke=(argv:string[],cwd:string)=>Bun.spawnSync(argv,{cwd,env,stdout:"pipe",stderr:"pipe"});
 try{
  const files=Object.keys(go.files);
  for(const [path,text] of Object.entries(go.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFixtureIndex(source,files);
  const args=[binary!,"units","plan","--for=go","--root",source];
  const observed=invoke([...args,"--json","--file",out],root);
  expect(observed.exitCode,observed.stderr.toString()).toBe(0);
  expect(observed.stderr.toString()).toContain("units.native-go-plan.served");
  const graph=JSON.parse(observed.stdout.toString());
  const toolchain=graph.units[0].toolchain.id as string;
  const {GOOS:goos,GOARCH:goarch,CGO_ENABLED:cgo}=graph.units[0].action.env;
  expect(toolchain).toMatch(/^go version go/);
  const options={policy:readUnitsPolicyV1(policy),tests:true,toolchain,context:{goos:goos!,goarch:goarch!,goMinor:Number(/go1\.(\d+)/.exec(toolchain)?.[1]),cgo:cgo==="1",tags:[]}};
  const oracle=readUnitGraphV1(planGoUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},options).graph);
  expect(graph.units.map((unit:{id:string})=>unit.id)).toEqual(go.units);
  expect(observed.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  const packageProbe=invoke(["go","list","-f","{{.ImportPath}}|{{join .GoFiles \",\"}}|{{join .XTestGoFiles \",\"}}","./..."],source);
  expect(packageProbe.exitCode,packageProbe.stderr.toString()).toBe(0);
  const actions=new Map(oracle.units.map(unit=>[unit.id,unit.sources.map(path=>path.split("/").at(-1)).join(",")]));
  for(const row of packageProbe.stdout.toString().trim().split(/\r?\n/)){
   const [id,own,tests]=row.split("|");
   expect(actions.get("go:"+id)).toBe(own!);
   if(tests)expect(actions.get("go:"+id+"#test")).toBe(tests);
  }
  const german=invoke([...args,"--language=de"],root);
  expect(german.exitCode,german.stderr.toString()).toBe(0);
  expect(german.stdout.toString()).toBe(`Kompilationseinheiten: ${go.units.length}, Kanten: ${go.edges}, Ebenen: ${go.layers}\n`);
 }finally{rmSync(area,{force:true,recursive:true});}
},180000);

test.skipIf(!binary||!artifacts)("Go worker keeps workspace vectors and physical overlays exact",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ugv-"));
 try {
  const fixture=vectors.go.plan[0]!,files=Object.keys(fixture.files).filter(path=>!path.endsWith(".txt")),physical="a/📦️parts/a.go";
  for(const [path,text] of Object.entries(fixture.files)){
   const file=join(area,path==="a/a.go"?physical:path);
   mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);
  }
  const toolchain="go version go1.25.0 linux/amd64",context=fixture.context;
  const request={version:1,language:"go",files,toolchain,context,replacements:[["a/a.go",physical]]};
  expect(new Ajv({strict:true}).validate(wire,request)).toBe(true);
  const worker=(document:unknown)=>Bun.spawnSync([binary!,wire.definitions.Worker.const.argument],{
   cwd:area,stdin:Buffer.from(JSON.stringify(document)),stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_LANGUAGE:"en"},
  });
  const observed=worker(request);
  expect(observed.exitCode,observed.stderr.toString()).toBe(0);
  const realPath=(path:string)=>path==="a/a.go"?physical:path;
  const oracle=readUnitGraphV1(planGoUnitsV1({files,read:path=>readFileSync(join(area,realPath(path)),"utf8"),realPath},
   {policy:readUnitsPolicyV1(policy),tests:true,context,toolchain}).graph);
  expect(JSON.parse(observed.stdout.toString()).graph).toEqual(oracle);
  const emission={...request,bazelLanguage:"de"};
  expect(new Ajv({strict:true}).validate(wire,emission)).toBe(true);
  const rendered=worker(emission);
  expect(rendered.exitCode,rendered.stderr.toString()).toBe(0);
  expect(JSON.parse(rendered.stdout.toString()).bazel).toBe(bazelUnitsV1(planUnitsV1(oracle),{
   runner:"//:runner",load:"//:units.bzl",specRoot:"specs",policy:readUnitsPolicyV1(policy),environment:{SEMIO_LANGUAGE:"de"},
   extraInputs:unit=>unit.sources[0]?.startsWith("inner/")?["inner/go.mod"]:["go.mod"],
  }));
  const foreign=worker({...request,replacements:[["a/a.go","../foreign.go"]]});
  expect(foreign.exitCode).toBe(wire.definitions.Worker.const.unavailable);
  expect(foreign.stdout.toString()).toBe("");
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary||!artifacts)("Go native preparation follows canonical member trees and in-root modules",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ugp-")),source=join(area,"source");
 const write=(path:string,text:string)=>{const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 const files=Object.keys(goOverlay.files).filter(path=>!goOverlay.unlisted.includes(path));
 try{
  for(const [path,text] of Object.entries(goOverlay.files))write(path,text);
  const toolchain="go version go1.25.0 linux/amd64",context={goos:"linux",goarch:"amd64",goMinor:25,cgo:false,tags:[]};
  const request={version:1,language:"go",files,toolchain,context,layout:readCanonicalGoLayoutV1()};
  expect(new Ajv({strict:true}).validate(wire,request)).toBe(true);
  const worker=(document:unknown=request)=>Bun.spawnSync([binary!,wire.definitions.Worker.const.argument],{
   cwd:source,stdin:Buffer.from(JSON.stringify(document)),stdout:"pipe",stderr:"pipe",env:{...process.env,SEMIO_LANGUAGE:"en"},
  });
  const modules=files.filter(path=>path.endsWith("go.mod")).map(path=>dirname(join(source,path)));
  const overlay=await canonicalGoOverlayV1(source,modules);
  const read=(path:string)=>readFileSync(join(source,path),"utf8");
  const retained=applyGoOverlayV1({files,read},source,overlay.replace,overlay.excludedDirectories);
  const graph=readUnitGraphV1(planGoUnitsV1(retained,{policy:readUnitsPolicyV1(policy),tests:true,context,toolchain}).graph);
  const edge=(path:string)=>relative(source,path).split(sep).join("/");
  const exact=worker({version:1,language:"go",files:retained.files,toolchain,context,
   replacements:Object.entries(overlay.replace).map(([from,to])=>[edge(from),edge(to)])});
  expect(exact.exitCode,exact.stderr.toString()).toBe(0);
  expect(JSON.parse(exact.stdout.toString()).graph).toEqual(graph);
  const output=worker();
  expect(output.exitCode,output.stderr.toString()).toBe(0);
  expect(JSON.parse(output.stdout.toString()).graph).toEqual(graph);
  expect(Object.fromEntries(graph.units.map(unit=>[unit.id,unit.sources]))).toEqual(goOverlay.sources);
  const virtual=Object.keys(overlay.replace).find(path=>path.startsWith(source)&&path.endsWith("_test.go"))!;
  writeFileSync(virtual,"package oven\n");
  const collision=worker();
  expect(collision.exitCode).toBe(wire.definitions.Worker.const.unavailable);
  expect(collision.stdout.toString()).toBe("");
  rmSync(virtual);
  write("go.mod",goOverlay.files["go.mod"].replace("./🧫️fixtures/remote","../foreign"));
  const foreign=worker();
  expect(foreign.exitCode).toBe(wire.definitions.Worker.const.unavailable);
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary||!artifacts)("public native Go emission matches retained Bazel and Nx rules and Starlark syntax",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ugb-"));
 const source=join(area,"source"),nx=join(area,"nx"),bazel=join(area,"bazel");
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",GOWORK:"off",GOTOOLCHAIN:"local",GOPROXY:"off"};
 const invoke=(argv:string[],cwd:string)=>Bun.spawnSync(argv,{cwd,env,stdout:"pipe",stderr:"pipe"});
 try{
  const files=Object.keys(go.files);
  for(const [path,text] of Object.entries(go.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFixtureIndex(source,files);
  for(const [format,out] of [["bazel",bazel],["nx",nx]] as const){
   const result=invoke([binary!,"units","emit",format,"--for=go","--language=de","--root",source,"--out",out],root);
   expect(result.exitCode,result.stderr.toString()).toBe(0);
   expect(result.stderr.toString()).toContain("units.native-go-plan.served");
   if(format==="bazel")expect(result.stderr.toString()).toContain("units.native-bazel-emit.served");
  }
  const targets=JSON.parse(readFileSync(join(nx,"targets.json"),"utf8")) as readonly NxUnitTargetV1[];
  const sample=JSON.parse(readFileSync(join(nx,targets[0]!.command[4]!),"utf8"));
  const toolchain=sample.toolchain.id as string;
  const {GOOS:goos,GOARCH:goarch,CGO_ENABLED:cgo}=sample.action.env;
  const rules=readUnitsPolicyV1(policy),options={policy:rules,tests:true,toolchain,
   context:{goos,goarch,goMinor:Number(/go1\.(\d+)/.exec(toolchain)?.[1]),cgo:cgo==="1",tags:[]}};
  const plan=planUnitsV1(readUnitGraphV1(planGoUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},options).graph));
  const specRoot="specs",actual=readFileSync(join(bazel,"BUILD.bazel"),"utf8");
  expect(actual).toBe(bazelUnitsV1(plan,{runner:"//:runner",load:"//:units.bzl",specRoot,policy:rules,extraInputs:()=>["go.mod"],environment:{SEMIO_LANGUAGE:"de"}}));
  expect(readFileSync(join(bazel,"units.bzl"),"utf8")).toBe(UNITS_BZL_V1);
  expect(targets).toEqual(nxUnitTargetsV1(plan,{outputRoot:".units",specRoot,command:["repo","units"]}));
  for(const [path,text] of Object.entries(unitSpecsV1(plan,specRoot))){
   expect(readFileSync(join(nx,path),"utf8")).toBe(text);
   expect(readFileSync(join(bazel,path),"utf8")).toBe(text);
  }
  const ast=invoke(["python3","-c","import ast,json,pathlib,sys\ncalls=ast.parse(pathlib.Path(sys.argv[1]).read_text()).body\nrows=[{row.arg:ast.literal_eval(row.value) for row in call.value.keywords} for call in calls[1:]]\nprint(json.dumps(next(row['dep_srcs'] for row in rows if row['unit']==sys.argv[2])))",join(bazel,"BUILD.bazel"),go.bazel.unit],source);
  expect(ast.exitCode,ast.stderr.toString()).toBe(0);
  expect(JSON.parse(ast.stdout.toString())).toEqual(go.bazel.dependencySources);
 }finally{rmSync(area,{force:true,recursive:true});}
},180000);

test.skipIf(!binary||!artifacts)("public native coordinator preserves indexed and untracked Git selection",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ui-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  for(const [path,text] of Object.entries(indexed.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFileSync(join(source,".gitignore"),indexed.ignore);
  writeFixtureIndex(source,[indexed.staged,indexed.removed]);
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const result=Bun.spawnSync([binary!,"units","plan","--for=wit","--root",source,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-coordinator.served");
  const read=(name:string)=>readFileSync(join(source,name),"utf8");
  const oracle=readUnitGraphV1(planWitUnitsV1({files:indexed.inventory,read},{policy:readUnitsPolicyV1(policy),toolchain:"owned wit parser v1"}).graph);
  expect(result.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  const selected=JSON.parse(result.stdout.toString()).units.flatMap((unit:{sources:string[]})=>unit.sources).sort();
  expect(selected).toEqual(indexed.inventory);
  expect(selected).not.toContain(indexed.removed);
  const retained=Bun.spawnSync([binary!,"units","plan","--for=wit","--root",source,"--json"],{cwd:root,env:{...env,SEMIO_BUILD_WORKERS:"off"},stdout:"pipe",stderr:"pipe"});
  expect(retained.exitCode,retained.stderr.toString()).toBe(0);
  expect(retained.stderr.toString()).not.toContain("units.native-coordinator.served");
  expect(retained.stdout.toString()).toBe(result.stdout.toString());
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary||!artifacts)("native indexed WIT emission publishes exact Bazel specs directly",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "uwb-")),source=join(area,"source"),out=join(area,"bazel");
 try{
  for(const [path,text] of Object.entries(indexed.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFileSync(join(source,".gitignore"),indexed.ignore);
  writeFixtureIndex(source,[indexed.staged,indexed.removed]);
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const result=Bun.spawnSync([binary!,"units","emit","bazel","--for=wit","--root",source,"--out",out,"--language=de"],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:30000,
  });
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-coordinator.served");
  expect(result.stderr.toString()).toContain("units.native-bazel-emit.served");
  expect(result.stderr.toString()).not.toContain("door.load");
  expect(result.stdout.toString()).toBe(`2 gebaut, 0 aus dem Cache, 0 abgeschnitten, 0 fehlgeschlagen: ${out}\n`);
  const policyV1=readUnitsPolicyV1(policy),plan=planUnitsV1(readUnitGraphV1(planWitUnitsV1({
   files:indexed.inventory,read:path=>readFileSync(join(source,path),"utf8"),
  },{policy:policyV1,toolchain:"owned wit parser v1"}).graph));
  expect(readFileSync(join(out,"BUILD.bazel"),"utf8")).toBe(bazelUnitsV1(plan,{
   runner:"//:runner",load:"//:units.bzl",specRoot:"specs",policy:policyV1,environment:{SEMIO_LANGUAGE:"de"},
  }));
  expect(readFileSync(join(out,"units.bzl"),"utf8")).toBe(UNITS_BZL_V1);
  for(const [path,text] of Object.entries(unitSpecsV1(plan,"specs")))expect(readFileSync(join(out,path),"utf8")).toBe(text);
  const parsed=Bun.spawnSync([requireTestToolV1("python"),"-c","import ast,pathlib,sys\nprint(len(ast.parse(pathlib.Path(sys.argv[1]).read_text()).body))",join(out,"BUILD.bazel")],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000,
  });
  expect(parsed.exitCode,parsed.stderr.toString()).toBe(0);
  expect(parsed.stdout.toString()).toBe("3\n");
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary||!artifacts)("public indexed Python emission uses the registered tool and preserves spec bytes",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "upb-")),source=join(area,"source"),out=join(area,"bazel");
 try{
  const files=Object.keys(python.files);
  for(const [path,text] of Object.entries(python.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFixtureIndex(source,python.indexed);
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const result=Bun.spawnSync([binary!,"units","emit","bazel","--for=python","--root",source,"--out",out],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:30000,
  });
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-coordinator.served");
  expect(result.stderr.toString()).toContain("units.native-bazel-emit.served");
  const rules=readUnitsPolicyV1(policy),build=readFileSync(join(out,"BUILD.bazel"),"utf8");
  const toolchain=/toolchain = "([^"]+)"/.exec(build)![1]!;
  expect(toolchain).toMatch(/^Python \d+\.\d+/);
  const plan=planUnitsV1(readUnitGraphV1(planPythonUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},
   {policy:rules,roots:[""],toolchain,pins:{}}).graph));
  expect(build).toBe(bazelUnitsV1(plan,{runner:"//:runner",load:"//:units.bzl",specRoot:"specs",policy:rules,environment:{SEMIO_LANGUAGE:"en"}}));
  for(const [path,text] of Object.entries(unitSpecsV1(plan,"specs")))expect(readFileSync(join(out,path),"utf8")).toBe(text);
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

for (const language of ["wit","python"] as const) {
 test.skipIf(!binary||!artifacts)(`public native ${language} Nx emission matches the retained bytes`,()=>{
  const area=mkdtempSync(join(realpathSync(artifacts!), "unx-")),source=join(area,"source"),out=join(area,"nx"),retained=join(area,"retained");
  try{
   const files=language==="wit"?indexed.files:python.files;
   for(const [path,value] of Object.entries(files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,value);}
   if(language==="wit")writeFileSync(join(source,".gitignore"),indexed.ignore);
   writeFixtureIndex(source,language==="wit"?[indexed.staged,indexed.removed]:python.indexed);
   const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
   const locale=language==="wit"?"de":"en";
   const emit=(destination:string,environment:typeof env)=>Bun.spawnSync([binary!,"units","emit","nx",`--for=${language}`,"--root",source,"--out",destination,`--language=${locale}`],{
    cwd:root,env:environment,stdout:"pipe",stderr:"pipe",timeout:30000,
   });
   const result=emit(out,env),reference=emit(retained,{...env,SEMIO_BUILD_WORKERS:"off"} as typeof env);
   expect(result.exitCode,result.stderr.toString()).toBe(0);
   expect(reference.exitCode,reference.stderr.toString()).toBe(0);
   expect(result.stderr.toString()).toContain("units.native-nx-emit.served");
   expect(result.stderr.toString()).not.toContain("door.load");
   expect(reference.stderr.toString()).not.toContain("units.native-nx-emit.served");
   expect(result.stdout.toString()).toBe(reference.stdout.toString().replace(retained,out));
   const bytes=readFileSync(join(out,"targets.json"),"utf8"),targets=JSON.parse(bytes);
   expect(bytes).toBe(readFileSync(join(retained,"targets.json"),"utf8"));
   expect(new Ajv({strict:false}).validate({$ref:"#/definitions/NxTargets",definitions:unitSchema.definitions},targets)).toBe(true);
   const policyV1=readUnitsPolicyV1(policy),read=(path:string)=>readFileSync(join(source,path),"utf8");
   const toolchain=JSON.parse(readFileSync(join(out,targets[0].command[4]),"utf8")).toolchain.id as string;
   const graph=language==="wit"?planWitUnitsV1({files:indexed.inventory,read},{policy:policyV1,toolchain}).graph
    :planPythonUnitsV1({files:Object.keys(files),read},{policy:policyV1,toolchain,roots:[""],pins:{}}).graph;
   const plan=planUnitsV1(readUnitGraphV1(graph));
   expect(bytes).toBe(JSON.stringify(nxUnitTargetsV1(plan,{outputRoot:".units",specRoot:"specs",command:["repo","units"]}),null,2)+"\n");
   for(const [path,value] of Object.entries(unitSpecsV1(plan,"specs"))){
    expect(readFileSync(join(out,path),"utf8")).toBe(value);
    expect(readFileSync(join(retained,path),"utf8")).toBe(value);
   }
  }finally{rmSync(area,{force:true,recursive:true});}
 },90000);
}

test("retained Nx renderer matches the independent neutral byte oracle",()=>{
 const validator=new Ajv({strict:false}).compile({$ref:"#/definitions/NxTargets",definitions:unitSchema.definitions});
 for(const row of vectors.nxEmission){
  const graph=structuredClone(vectors.graphs.find(({name})=>name===row.graph)!.graph);
  if(row.consumeBoth)graph.units.find(({id})=>id==="go:c")!.dependencies[0]!.use="both";
  const targets=nxUnitTargetsV1(planUnitsV1(readUnitGraphV1(graph)),{specRoot:"specs",outputRoot:".units",command:["repo","units"]});
  expect(validator(targets),row.graph).toBe(true);
  if(row.sha256===null)continue;
  const bytes=Buffer.from(JSON.stringify(targets,null,2)+"\n");
  expect(bytes.byteLength,row.graph).toBe(row.bytes);
  expect(createHash("sha256").update(bytes).digest("hex"),row.graph).toBe(row.sha256);
 }
});

for (const language of ["wit","python"] as const) {
 test.skipIf(!binary||!artifacts)(`public native ${language} Nx emission matches the retained bytes`,async()=>{
  const area=mkdtempSync(join(realpathSync(artifacts!), "unx-")),source=join(area,"source"),out=join(area,"nx"),retained=join(area,"retained");
  try{
   const files=language==="wit"?indexed.files:python.files;
   for(const [path,value] of Object.entries(files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,value);}
   if(language==="wit")writeFileSync(join(source,".gitignore"),indexed.ignore);
   writeFixtureIndex(source,language==="wit"?[indexed.staged,indexed.removed]:python.indexed);
   const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
   const locale=language==="wit"?"de":"en";
   const emit=(destination:string,environment:NodeJS.ProcessEnv)=>Bun.spawnSync([binary!,"units","emit","nx",`--for=${language}`,"--root",source,"--out",destination,`--language=${locale}`],{
    cwd:root,env:environment,stdout:"pipe",stderr:"pipe",timeout:30000,
   });
   const began=performance.now(),result=emit(out,env),nativeElapsed=performance.now()-began;
   expect(result.exitCode,result.stderr.toString()).toBe(0);
   expect(result.stderr.toString()).toContain("units.native-nx-emit.served");
   expect(result.stderr.toString()).not.toContain("door.load");
   const bytes=readFileSync(join(out,"targets.json"),"utf8"),targets=JSON.parse(bytes);
   expect(new Ajv({strict:false}).validate({$ref:"#/definitions/NxTargets",definitions:unitSchema.definitions},targets)).toBe(true);
   const policyV1=readUnitsPolicyV1(policy),read=(path:string)=>readFileSync(join(source,path),"utf8");
   const toolchain=JSON.parse(readFileSync(join(out,targets[0].command[4]),"utf8")).toolchain.id as string;
   if(language==="wit")expect(toolchain).toBe("owned wit parser v1");
   else expect(toolchain).toMatch(/^Python 3\.\d+\.\d+/);
   const retainedLines:string[]=[];
   await runUnitsCommandV1(root,["emit","nx",`--for=${language}`,"--root",source,"--out",retained,`--language=${locale}`],{
    write:line=>retainedLines.push(line),language:preferred=>preferred??locale,
    progress:async()=>{},check:()=>{},signal:new AbortController().signal,
    files:async directory=>{expect(directory).toBe(source);return language==="wit"?indexed.inventory:Object.keys(files);},
    run:async argv=>{expect(argv).toEqual(["python3","--version"]);return {code:0,output:toolchain+"\n"};},
   });
   expect(result.stdout.toString()).toBe(retainedLines.join("\n").replace(retained,out)+"\n");
   expect(bytes).toBe(readFileSync(join(retained,"targets.json"),"utf8"));
   if(process.env.SEMIO_UNITS_TEST_RETAINED_PUBLIC==="1"){
    const retainedPublic=join(area,"retained-public");
    const start=performance.now(),reference=emit(retainedPublic,{...env,SEMIO_BUILD_WORKERS:"off"});
    expect(reference.exitCode,reference.stderr.toString()).toBe(0);
    expect(reference.stderr.toString()).not.toContain("units.native-nx-emit.served");
    expect(result.stdout.toString()).toBe(reference.stdout.toString().replace(retainedPublic,out));
    expect(bytes).toBe(readFileSync(join(retainedPublic,"targets.json"),"utf8"));
    console.log(`Units Nx ${language}: public retained ${(performance.now()-start).toFixed(1)} ms`);
   }
   const graph=language==="wit"?planWitUnitsV1({files:indexed.inventory,read},{policy:policyV1,toolchain}).graph
    :planPythonUnitsV1({files:Object.keys(files),read},{policy:policyV1,toolchain,roots:[""],pins:{}}).graph;
   const plan=planUnitsV1(readUnitGraphV1(graph));
   expect(bytes).toBe(JSON.stringify(nxUnitTargetsV1(plan,{outputRoot:".units",specRoot:"specs",command:["repo","units"]}),null,2)+"\n");
   for(const [path,value] of Object.entries(unitSpecsV1(plan,"specs"))){
    expect(readFileSync(join(out,path),"utf8")).toBe(value);
    expect(readFileSync(join(retained,path),"utf8")).toBe(value);
   }
   if(language==="wit"){
    const first=targets[0] as NxUnitTargetV1,receipts=join(area,"receipts");
    const useSpec=Bun.spawnSync([binary!,"units","exec","--root",source,"--spec",join(out,first.command[4]!),"--out-root",receipts],{
     cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:30000,
    });
    expect(useSpec.exitCode,useSpec.stderr.toString()).toBe(0);
    expect(JSON.parse(readFileSync(join(receipts,first.name,"out.json"),"utf8"))).toMatchObject({ok:true,unit:first.unit});
    const refused=join(area,"refused"),occupied=join(refused,"targets.json");
    mkdirSync(occupied,{recursive:true});
    writeFileSync(join(occupied,"owner"),"original bytes");
    const failed=emit(refused,env);
    expect(failed.exitCode).toBe(1);
    expect(failed.stdout.toString()).toBe("");
    expect(failed.stderr.toString()).toContain("units.native-nx-emit.served");
    expect(failed.stderr.toString()).not.toContain("door.load");
    expect(readFileSync(join(occupied,"owner"),"utf8")).toBe("original bytes");
    expect(readFileSync(join(refused,first.command[4]!),"utf8")).toBe(readFileSync(join(out,first.command[4]!),"utf8"));
   }
   console.log(`Units Nx ${language}: public native ${nativeElapsed.toFixed(1)} ms`);
  }finally{rmSync(area,{force:true,recursive:true});}
 },90000);
}

test.skipIf(!binary||!artifacts)("public native .NET plans preserve compile ownership and package edges",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "ud-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  const files=Object.keys(languages.dotnet.files);
  for(const [path,text] of Object.entries(languages.dotnet.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const result=Bun.spawnSync([binary!,"units","plan","--for=dotnet","--root",source,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-dotnet-plan.served");
  const returned=JSON.parse(result.stdout.toString()),toolchain=returned.units[0].toolchain.id;
  const read=(name:string)=>readFileSync(join(source,name),"utf8");
  const oracle=readUnitGraphV1(planDotnetUnitsV1({files,read},{policy:readUnitsPolicyV1(policy),toolchain}).graph);
  expect(new Ajv({strict:false}).validate({$ref:"#/definitions/Graph",definitions:unitSchema.definitions},returned)).toBe(true);
  expect(result.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  expect(oracle.units.map(unit=>unit.kind).sort()).toEqual(["binary","library","test"]);
  expect(oracle.units.flatMap(unit=>unit.dependencies.map(edge=>edge.use)).sort()).toEqual(["implementation","implementation"]);
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

const retained=process.env.SEMIO_UNITS_TEST_RETAINED;

test.skipIf(!binary||!artifacts||!retained)("public native C++ plans preserve the owned CMake target model and header closure",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "uc-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  for(const [path,text] of Object.entries(cpp.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const args=["units","plan","--for=cpp","--root",source,"--json"];
  const oracle=Bun.spawnSync([retained!,...args],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
  const native=Bun.spawnSync([binary!,...args,"--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(native.exitCode,native.stderr.toString()).toBe(0);
  expect(native.stderr.toString()).toContain("units.native-cpp-plan.served");
  const returned=JSON.parse(native.stdout.toString());
  expect(new Ajv({strict:false}).validate({$ref:"#/definitions/Graph",definitions:unitSchema.definitions},returned)).toBe(true);
  expect(native.stdout.toString()).toBe(oracle.stdout.toString());
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(returned));
  expect(returned.units.map((unit:{id:string})=>unit.id).sort()).toEqual(cpp.units);
  expect(returned.units.find((unit:{id:string})=>unit.id==="cpp:core").inputs).toEqual(cpp.libraryInputs);
  expect(returned.units.find((unit:{id:string})=>unit.id==="cpp:front").dependencies).toEqual(cpp.executableEdges);
 }finally{rmSync(area,{force:true,recursive:true});}
},90000);

test.skipIf(!binary||!artifacts)("public native Python plans preserve import cycles, stub ownership and exact graph bytes",()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!),"up-")),source=join(area,"source"),out=join(area,"out.json");
 try{
  const files=Object.keys(python.files);
  for(const [path,text] of Object.entries(python.files)){const file=join(source,path);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  const excluded=join(source,python.ignored);mkdirSync(dirname(excluded),{recursive:true});writeFileSync(excluded,"import unrelated\n");
  const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
  const result=Bun.spawnSync([binary!,"units","plan","--for=python","--root",source,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stderr.toString()).toContain("units.native-python-plan.served");
  const graph=JSON.parse(result.stdout.toString()),toolchain=graph.units[0].toolchain.id;
  const oracle=readUnitGraphV1(planPythonUnitsV1({files,read:path=>readFileSync(join(source,path),"utf8")},{policy:readUnitsPolicyV1(policy),roots:[""],toolchain,pins:{}}).graph);
  expect(new Ajv({strict:false}).validate({$ref:"#/definitions/Graph",definitions:unitSchema.definitions},graph)).toBe(true);
  expect(result.stdout.toString()).toBe(JSON.stringify(oracle,null,2)+"\n");
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
  expect(oracle.units.map(unit=>unit.id).sort()).toEqual(python.units);
  const cycle=oracle.units.find(unit=>unit.id==="python:cycle:pkg.api")!;
  expect(cycle.sources).toEqual(python.cycleSources);
  expect<unknown>(cycle.dependencies).toEqual(python.cycleDependencies);
  expect(cycle.externals).toEqual(python.cycleExternals);
  const ast="import ast, json, sys\nsources=json.load(sys.stdin)\nprint(json.dumps({path:[ast.unparse(row) for row in sorted((node for node in ast.walk(ast.parse(text)) if isinstance(node,(ast.Import,ast.ImportFrom))),key=lambda node:(node.lineno,node.col_offset))] for path,text in sources.items() if path.endswith('.py')}))\n";
  const imports=Bun.spawnSync([binary!,"tools","exec","--light","python3","--","-I","-c",ast],{cwd:root,env:{...env,SEMIO_REPO_PROFILE:"0"},stdin:Buffer.from(JSON.stringify(python.files)),stdout:"pipe",stderr:"pipe"});
  expect(imports.exitCode,imports.stderr.toString()).toBe(0);
  expect(JSON.parse(imports.stdout.toString())).toEqual(python.imports);
  writeFixtureIndex(source,python.indexed);
  const direct=Bun.spawnSync([binary!,"units","plan","--for=python","--root",source,"--json","--file",out],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(direct.exitCode,direct.stderr.toString()).toBe(0);
  expect(direct.stderr.toString()).toContain("units.native-coordinator.served");
  expect(direct.stdout.toString()).toBe(result.stdout.toString());
  expect(readFileSync(out,"utf8")).toBe(JSON.stringify(oracle));
 }finally{rmSync(area,{force:true,recursive:true});}
},60000);

test.skipIf(!binary || !artifacts)("public native WIT run uses the retained receipt keys and early cutoff",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "wit-run-")),source=join(area,"source");
 const native=join(area,"native"),reference=join(area,"retained"),report=join(area,"run.json");
 const files=Object.keys(witRun.files);
 const common=["run","--for=wit","--root",source,"--only",witRun.only,"--concurrency=4","--json"];
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
 const start=(args:string[],status=0)=>{
  const response=Bun.spawnSync([binary!,"units",...args],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000});
  expect(response.exitCode,response.stderr.toString()).toBe(status);
  expect(response.stderr.toString()).toContain("units.native-wit-run.served");
  expect(response.stderr.toString()).not.toContain("door.load");
  return JSON.parse(response.stdout.toString());
 };
 const referenceRun=async(args:string[],status=0)=>{
  const outputs:string[]=[];
  const ports:UnitsCommandPortsV1={write:line=>outputs.push(line),progress:async()=>{},check:()=>{},
    signal:new AbortController().signal,language:language=>language??"en",
    files:async()=>files,run:async()=>{throw Error("WIT has no external action");}};
  let code=0;
  try {await runUnitsCommandV1(root,args,ports);} catch(error){code=1;if(status===0)throw error;}
  expect(code).toBe(status);
  return JSON.parse(outputs.at(-1)!);
 };
 const stable=(result:any)=>({...result,units:result.units.map((unit:any)=>({...unit,milliseconds:0}))});
 const expected=(result:any,round:keyof typeof witRun.rounds)=>{
  expect(result.units.map((unit:any)=>unit.id)).toEqual(witRun.ids);
  expect(result.units.map((unit:any)=>unit.status)).toEqual(witRun.rounds[round].statuses);
  expect(result.units.map((unit:any)=>unit.cutoff)).toEqual(witRun.rounds[round].cutoffs);
 };
 try{
  for(const [name,text] of Object.entries(witRun.files)){const file=join(source,name);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);}
  writeFixtureIndex(source,files);
  const observed=start([...common,"--receipts",native,"--file",report]);
  const retained=await referenceRun([...common,"--receipts",reference]);
  expected(observed,"initial");
  expect(stable(observed)).toEqual(stable(retained));
  expect(JSON.parse(readFileSync(report,"utf8"))).toEqual(observed);
  if(process.platform!=="win32"){
   const key=observed.units[0].key as string;
   const receipt=["receipts",key.slice(0,2),key+".json"];
   expect(statSync(join(native,...receipt)).mode&0o777).toBe(statSync(join(reference,...receipt)).mode&0o777);
   expect(statSync(join(native,"receipts")).mode&0o777).toBe(statSync(join(reference,"receipts")).mode&0o777);
  }

  const crossRead=start([...common,"--receipts",reference]);
  expected(crossRead,"hits");
  expect(stable(crossRead)).toEqual(stable(await referenceRun([...common,"--receipts",native])));
  const original=witRun.files["types/value.wit"];
  writeFileSync(join(source,witRun.producer),original+witRun.comment);
  const nativeCutoff=start([...common,"--receipts",native]);
  const retainedCutoff=await referenceRun([...common,"--receipts",reference]);
  expected(nativeCutoff,"rebuild");
  expect(stable(nativeCutoff)).toEqual(stable(retainedCutoff));
  writeFileSync(join(source,witRun.producer),original+witRun.invalid);
  const failed=start([...common,"--receipts",native],1);
  expected(failed,"failure");
  expect(stable(failed)).toEqual(stable(await referenceRun([...common,"--receipts",reference],1)));
  writeFileSync(join(source,witRun.producer),original);
  const shared=join(area,"shared"),args=[binary!,"units",...common,"--receipts",shared];
  const concurrent=[0,1,2].map(()=>Bun.spawn(args,{cwd:root,env,stdout:"pipe",stderr:"pipe"}));
  for(const child of concurrent){
   const [code,stderr,stdout]=await Promise.all([child.exited,new Response(child.stderr).text(),new Response(child.stdout).text()]);
   expect(code,stderr).toBe(0);
   expect(stderr).toContain("units.native-wit-run.served");
   expect(stable(JSON.parse(stdout)).units.map((unit:any)=>unit.key)).toEqual(observed.units.map((unit:any)=>unit.key));
  }
  expected(start([...common,"--receipts",shared]),"hits");
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);

test.skipIf(!binary||!artifacts||process.platform==="win32")("SIGTERM cancels a public native WIT run before it publishes receipts",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "wit-run-cancel-")),source=join(area,"source");
 const report=join(area,"report.json"),receipts=join(area,"receipts");
 try{
  mkdirSync(source,{recursive:true});
  writeFileSync(join(source,"large.wit"),"package fixture:cancel; /*"+" ".repeat(7*1024*1024)+"*/ world cancel {}");
  writeFixtureIndex(source,["large.wit"]);
  writeFileSync(report,"previous report");
  const child=Bun.spawn([binary!,"units","run","--for=wit","--root",source,"--receipts",receipts,"--file",report],{
   cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"},stdout:"pipe",stderr:"pipe",
  });
  const reader=child.stderr.getReader(),decoder=new TextDecoder();
  let diagnostics="";
  while(!diagnostics.includes("units.native-wit-run.started")){
   const row=await reader.read();
   if(row.done)break;
   diagnostics+=decoder.decode(row.value,{stream:true});
  }
  expect(diagnostics).toContain("units.native-wit-run.started");
  child.kill("SIGTERM");
  expect(await child.exited).toBe(130);
  expect(readFileSync(report,"utf8")).toBe("previous report");
  expect(existsSync(receipts)).toBe(false);
 }finally{rmSync(area,{force:true,recursive:true});}
},10000);

test.skipIf(!binary||!artifacts)("public native WIT inventory matches Git deletion and ignore semantics across a mutation",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "wit-inv-")),source=join(area,"source");
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
 const collect=async(expected:string[])=>{
  const oracle=Bun.spawnSync([binary!,"tools","exec","--light","git","--","-C",source,"ls-files","-z","-t","-c","-d","-o",
    "--exclude-standard","--",":(glob)**/*.wit"],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000});
  expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
  const rows=oracle.stdout.toString().split("\0").filter(Boolean);
  const missing=new Set(rows.filter(row=>row.startsWith("R ")).map(row=>row.slice(2)));
  const files=[...new Set(rows.filter(row=>!row.startsWith("R ")).map(row=>row.slice(2)))].filter(path=>!missing.has(path)).sort();
  expect(files).toEqual(expected);
  const candidates=Bun.spawnSync([binary!,"tools","exec","--light","git","--","-C",source,
    ...inventoryContract.definitions.Indexed.const.arguments,":(glob)**/*.wit"],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000});
  expect(candidates.exitCode,candidates.stderr.toString()).toBe(0);
  expect((await projectIndexedUnitSourcesV1(source,candidates.stdout.toString(),new AbortController().signal)).sort()).toEqual(files);
  const native=Bun.spawnSync([binary!,"units","plan","--for=wit","--root",source,"--json"],{
   cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000,
  });
  expect(native.exitCode,native.stderr.toString()).toBe(0);
  expect(native.stderr.toString()).toContain("units.native-coordinator.served");
  expect(JSON.parse(native.stdout.toString()).units.flatMap((unit:{sources:string[]})=>unit.sources).sort()).toEqual(files);
 };
 try{
  for(const [name,text] of Object.entries(witInventory.files)){
   const file=join(source,name);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);
  }
  writeFixtureIndex(source,witInventory.tracked);
  writeFixtureIndex(join(source,"nested"),["inside.wit"]);
  await collect(witInventory.initial);
  const moved=join(source,witInventory.added);mkdirSync(dirname(moved),{recursive:true});
  writeFileSync(moved,readFileSync(join(source,witInventory.removed)));
  rmSync(join(source,witInventory.removed));
  await collect(witInventory.updated);
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);
