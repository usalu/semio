import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {tmpdir} from "node:os";
import generatedFixture from "./generated-closure.json" with {type:"json"};
import unitCeilings from "./unit-ceilings.json" with {type:"json"};
import Ajv from "ajv";
import {appendFileSync,existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {runLimitsCliV1} from "../🟦️.ts";
import {limitsAdmitCratesV1,limitsMeasureCrateV1,limitsReadCrateV1} from "../../🦀️crates/🟦️.ts";
import messages from "../../📖️texts/🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./source-report.json" with {type:"json"};
import cargoFixture from "./cargo-report.json" with {type:"json"};
import tomlFixture from "./cargo-toml.json" with {type:"json"};
import auth from "../../🔣️.json" with {type:"json"};
import lockFixture from "../../🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};

import watchFixture from "./watch.json" with {type:"json"};
import {limitsWatchStateV1,limitsWatchStepV1} from "../../👁️watch/🟦️.ts";


const executable=process.env.SEMIO_NATIVE_LIMITS_CLI,output=process.env.SEMIO_NATIVE_LIMITS_FIXTURES,checkout=resolve(process.cwd());
const modules="🧰️framework/🛍️products/🦑️repo/🔨️modules",registryPath=`${modules}/🚀️launcher/🗂️registry/🔣️.json`,limits=`${modules}/📚️library/🏗️build/🚧️limits/🔣️.json`;

function prepare(root:string){
 const write=(file:string,data:string|Uint8Array)=>{
  const path=join(root,file);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,data);
 };
 write("package.json",JSON.stringify({workspaces:[]}));write("📋️project.json","{}");
 const registry=JSON.parse(readFileSync(join(checkout,registryPath),"utf8"));
 for(const source of [registryPath,registry.language.protocol,registry.routing.catalogue,registry.restart.policy,limits])write(source,readFileSync(join(checkout,source)));
 return write;
}

test.skipIf(!executable||!output)("native source limits classify scripts, count both peak sources, and preserve the original report contract",async()=>{
 const root=mkdtempSync(join(output!,"limits-report-")),write=prepare(root),now=Date.now();
 for(const file of fixture.files)write(file.path,file.content.repeat(file.repeat));
 write(".cache/b/r/m/components/build-telemetry/units-fixture.jsonl",fixture.peakKeys.map(key=>JSON.stringify({key,peakRssBytes:16777216,atMs:key==="expired"?now-1_000_000_000:now})).join("\n")+"\n{bad record\n");
 const store=join(root,"store");
 write(".cache/f/machine.json",JSON.stringify({originId:"fixture-origin",storeRoot:store}));
 write("store/v1/origins/first/memory.json",JSON.stringify({lastAlarms:fixture.fleetUnits.map(unit=>({atMs:now,owner:`rustc --crate-name ${unit}`,megabytes:1440}))}));
 const ajv=new Ajv({strict:false});const valid=ajv.compile({...schema,$ref:"#/definitions/Report"});
 const base={...process.env,SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:store};
 for(const [language,json] of [["en",true],["en",false],["de",false]] as const){
  const environment={...base,SEMIO_LANGUAGE:language},flags=json?["--json"]:[],args=[...fixture.selection,...flags];
  const native=Bun.spawnSync([executable!,"--repo",root,"limits",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
  const oracle:string[]=[];
  expect(native.exitCode,native.stderr.toString()).toBe(await runLimitsCliV1(root,args,environment,line=>oracle.push(line),{directory:root,check:{nowMs:now}}));
  if(json){
   const observed=JSON.parse(native.stdout.toString());
   expect(Object.keys(observed)[0]).toBe("aggregates");
   expect(valid(observed),JSON.stringify(valid.errors)).toBe(true);
   expect(observed).toEqual(JSON.parse(oracle.join("\n")));
   expect(observed).toMatchObject(fixture.report);
   expect(observed.rows.filter((row:{kind:string})=>row.kind==="debug").map((row:{item:string})=>row.item)).toEqual(fixture.expectedMarkers);
  }else expect(native.stdout.toString().trimEnd().split("\n").slice(1)).toEqual(oracle);
 }
 const run=(args:string[])=>Bun.spawnSync([executable!,"--repo",root,"limits",...args],{cwd:root,env:{...base,SEMIO_LANGUAGE:"en"},stdout:"pipe",stderr:"pipe"});
 expect(run(["scripts/near.ts","--json"]).exitCode).toBe(0);
 expect(run(["scripts/near.ts","--strict","--json"]).exitCode).toBe(1);
 const outside=run(["../outside.ts","--json"]);
 expect(outside.exitCode).toBe(2);expect(outside.stdout.toString()).toBe("");
 const refused=run(["missing.ts","--json"]);
 expect(refused.exitCode).toBe(2);expect(refused.stdout.toString()).toBe("");
});

test.skipIf(!executable||!output)("source-only all reports use the same cap and exclude generated paths", async()=>{
 const root=mkdtempSync(join(output!,"limits-all-")),write=prepare(root),now=Date.now();
 write("🧰️framework/fixture.js","// [DEBUG]\n".repeat(fixture.truncated.findings));
 write("🧰️framework/🗑️generated/ignored.js","// [DEBUG]\n");
 const environment={...process.env,SEMIO_LANGUAGE:"de",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
 const args=["--all","--strict","--json"];
 const result=Bun.spawnSync([executable!,"--repo",root,"limits",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
 const oracle:string[]=[];
 const code=await runLimitsCliV1(root,args,environment,line=>oracle.push(line),{directory:root,notice:()=>undefined,check:{nowMs:now}});
 expect(result.exitCode,result.stderr.toString()).toBe(code);
 const found=JSON.parse(result.stdout.toString());
 expect(found).toEqual(JSON.parse(oracle.join("\n")));
 expect(found.truncated).toBe(true);
 expect(found.files).toBe(1);
 expect(found.rows).toHaveLength(fixture.truncated.reported);
});

test.skipIf(!executable||!output||process.platform==="win32")("cancelling native limits returns 130 without a JSON fragment",async()=>{
 const root=mkdtempSync(join(output!,"limits-cancel-")),write=prepare(root),atMs=Date.now();
 write("slow.ts","export const value = 2;\n");
 const row=JSON.stringify({key:"build@sample",peakRssBytes:16777216,atMs})+"\n";
 write(".cache/b/r/m/components/build-telemetry/units-cancel.jsonl",row.repeat(fixture.cancellation.telemetryRows));
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
 const child=Bun.spawn([executable!,"--repo",root,"limits","slow.ts","--json"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
 const stderr=child.stderr.getReader(),text=new TextDecoder(),entered=messages.messages["inventory.native"].en;let diagnostic="";
 try {
  while(!diagnostic.includes(entered)){
   const event=await stderr.read();if(event.done)break;
   diagnostic+=text.decode(event.value,{stream:true});
  }
  expect(diagnostic).toContain(entered);child.kill("SIGINT");
  expect(await child.exited).toBe(130);
  expect(await new Response(child.stdout).text()).toBe("");
 } finally {stderr.releaseLock();if(child.exitCode===null)child.kill("SIGKILL");}
});

test.skipIf(!executable||!output)("native Cargo reports match the TypeScript evaluator and closed schema",async()=>{
 const root=mkdtempSync(join(output!,"limits-cargo-")),write=prepare(root),atMs=Date.now();
 for(const [path,value] of Object.entries(cargoFixture.files))write(path,value);
 write(".cache/b/r/m/components/build-telemetry/units-fixture.jsonl",cargoFixture.history.map(row=>JSON.stringify({...row,atMs})).join("\n")+"\n");
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
 const ajv=new Ajv({strict:false});const valid=ajv.compile({...schema,$ref:"#/definitions/Report"});
 for(const scope of cargoFixture.scopes){
  const args=[...scope,"--json"];
  const native=Bun.spawnSync([executable!,"--repo",root,"limits",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
  const oracle:string[]=[];
  const code=await runLimitsCliV1(root,args,environment,line=>oracle.push(line),{directory:root,notice:()=>undefined,check:{nowMs:atMs}});
  expect(native.exitCode,native.stderr.toString()).toBe(code);
  const observed=JSON.parse(native.stdout.toString());
  expect(valid(observed),JSON.stringify(valid.errors)).toBe(true);
  expect(observed,scope.join(" ")).toEqual(JSON.parse(oracle.join("\n")));
  if(scope.includes("--all"))expect(observed.rows.map((row:{kind:string})=>row.kind).sort()).toEqual([...cargoFixture.expectedKinds].sort());
 }
});

test.skipIf(!executable||!output||process.platform==="win32")("watch reads only complete fresh own-origin events, publishes the oracle report and exits on SIGINT",async()=>{
 const root=mkdtempSync(join(output!,"limits-watch-")),write=prepare(root),atMs=Date.now();
 const sample=watchFixture,store=join(root,"store"),folder=(origin:string)=>`store/v1/origins/${origin}`,segment=(origin:string)=>`${folder(origin)}/segments/000000000001.jsonl`;
 const absolute=join(root,segment(sample.origin)),published=join(root,folder(sample.origin),"limits.json");
 const disk=(path:string,origin=sample.origin,operation="put")=>JSON.stringify({hlc:`${atMs-6000}-0-${origin}`,path,operation})+"\n";
 for(const path of [sample.selected,sample.stale,sample.removed,sample.peerPath])write(path,sample.active);
 write(".cache/f/machine.json",JSON.stringify({originId:sample.origin,storeRoot:store}));
 write(segment(sample.origin),disk(sample.stale));write(segment(sample.peer),"");
 const environment={...process.env,SEMIO_LANGUAGE:"de",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:store};
 const child=Bun.spawn([executable!,"--repo",root,"limits","--watch"],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
 const terminal=child.stdout.getReader();const decoder=new TextDecoder();let text="";
 try{
  while(!text.includes(sample.origin)){
   const event=await terminal.read();if(event.done)break;
   text+=decoder.decode(event.value,{stream:true});
  }
  expect(text).toContain(messages.messages["watch.ready"].de.replace("{origin}",sample.origin));
  appendFileSync(join(root,segment(sample.peer)),disk(sample.peerPath,sample.peer));
  appendFileSync(absolute,disk(sample.removed,sample.origin,"delete")+disk("x.lua")+disk(sample.selected).trimEnd());
  await Bun.sleep(2400);expect(existsSync(published)).toBe(false);
  appendFileSync(absolute,"\n");
  for(let i=0;i<80&&!existsSync(published);i++)await Bun.sleep(100);
  expect(existsSync(published)).toBe(true);
  const observed=JSON.parse(readFileSync(published,"utf8"));
  const ajv=new Ajv({strict:false});const valid=ajv.compile({...schema,$ref:"#/definitions/Published"});
  expect(valid(observed),JSON.stringify(valid.errors)).toBe(true);
  expect(observed.paths).toBe(sample.expected.paths);
  expect(observed.report.counts.over).toBe(sample.expected.over);
  expect(existsSync(join(root,folder(sample.peer),"limits.json"))).toBe(false);
  const oracle:unknown[]=[];
  const files=[{path:sample.selected,atMs:atMs-6000,origin:sample.origin,operation:"put"},
   {path:sample.removed,atMs:atMs-6000,origin:sample.origin,operation:"delete"},{path:sample.peerPath,atMs:atMs-6000,origin:sample.peer,operation:"put"}];
  await limitsWatchStepV1({root,store,origin:sample.origin},limitsWatchStateV1(),{now:()=>observed.atMs,
   journal:()=>({events:files,cursor:{}}),publish:(_,value)=>oracle.push(value)});
  expect([observed]).toEqual(oracle);
  const displaced=store+"-paused";
  renameSync(store,displaced);
  const waitTerminal=async(pattern:string)=>{
   while(!text.includes(pattern)){
    const event=await terminal.read();if(event.done)break;
    text+=decoder.decode(event.value,{stream:true});
   }
   expect(text).toContain(pattern);
  };
  await waitTerminal(messages.messages["watch.error"].de.split("{reason}")[0]!);
  renameSync(displaced,store);
  rmSync(published);
  mkdirSync(published);
  appendFileSync(absolute,disk(sample.selected));
  await waitTerminal(messages.messages["watch.publish.error"].de.split("{reason}")[0]!);
  rmSync(published,{recursive:true});
  for(let i=0;i<70&&!existsSync(published);i++)await Bun.sleep(100);
  expect(JSON.parse(readFileSync(published,"utf8")).paths).toBe(1);
  child.kill("SIGINT");expect(await child.exited).toBe(0);
  for(;;){const event=await terminal.read();if(event.done)break;text+=decoder.decode(event.value,{stream:true});}
  expect(text).toContain("DARÜBER");
 }finally{terminal.releaseLock();if(child.exitCode===null)child.kill("SIGKILL");}
},25000);

test.skipIf(!executable||!output)("native Cargo resolves the shared lock and requirement worlds",()=>{
 for(const world of lockFixture.cases){
  const root=mkdtempSync(join(output!,"limits-lock-")),write=prepare(root);
  for(const [path,data] of Object.entries({...lockFixture.base,...world.patch}))if(data!==null)write(path,data);
  const files=world.manifests.filter(path=>existsSync(join(root,path)));
  if(!files.length)continue;
  const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
  const native=Bun.spawnSync([executable!,"--repo",root,"limits",...files,"--json"],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
  expect(native.exitCode,native.stderr.toString()).toBe(world.expected.length?1:0);
  const rows=JSON.parse(native.stdout.toString()).rows.filter((row:{kind:string})=>row.kind==="lock");
  const order=(pairs:string[][])=>pairs.sort((a,b)=>a.join()<b.join()?-1:1);
  expect(order(rows.map((row:{code:string;item:string})=>[row.code,row.item])),world.name).toEqual(order(world.expected));
 }
});

test.skipIf(!executable||!output)("native Cargo pages are clamped and oversized Rust inputs never enter a closure",async()=>{
 const root=mkdtempSync(join(output!,"limits-pages-")),write=prepare(root),atMs=Date.now();
 for(let index=0;index<=auth.crate.maximumCrates;index++){
  const name=`cargo-${String(index).padStart(3,"0")}`;
  const crate=`all/${name}`;
  write(`${crate}/Cargo.toml`,`[package]\nname="${name}"\nversion="0.1.0"\n[package.metadata.semio.rust-source-boundary]\nmaxActiveLines=5\n`);
  write(`${crate}/Cargo.lock`,`version=4\n[[package]]\nname="${name}"\nversion="0.1.0"\n`);
  if(index===auth.crate.maximumCrates){
   write(`${crate}/src/lib.rs`,"mod huge;\n");
   write(`${crate}/src/huge.rs`," ".repeat(auth.limits.maximumFileBytes+1));
   write(`${crate}/src/main.rs`,"fn main() {}\n".repeat(4));
  } else write(`${crate}/src/lib.rs`,"pub const VALUE:u8=1;\n");
 }
 const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
 const args=["all","--page","500","--json"];
 const native=Bun.spawnSync([executable!,"--repo",root,"limits",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
 const oracle:string[]=[];
 expect(native.exitCode,native.stderr.toString()).toBe(await runLimitsCliV1(root,args,environment,line=>oracle.push(line),{directory:root,notice:()=>undefined,check:{nowMs:atMs}}));
 const observed=JSON.parse(native.stdout.toString());
 expect(observed).toEqual(JSON.parse(oracle.join("\n")));
 expect(observed).toMatchObject({page:2,pages:2});
 expect(observed.rows.find((row:{kind:string})=>row.kind==="crate")).toMatchObject({value:5,detail:{files:1}});
},15000);

test.skipIf(!executable||!output)("Cargo TOML recognizes valid and invalid document shapes against Bun.TOML",()=>{
 const root=mkdtempSync(join(output!,"limits-toml-")),write=prepare(root);
 write("Cargo.lock",tomlFixture.lock);
 const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:undefined};
 for(const sample of tomlFixture.documents){
  const document=tomlFixture.base+sample.extension;
  let accepted=true;
  try{Bun.TOML.parse(document);}catch{accepted=false;}
  expect(accepted,sample.name).toBe(sample.valid);
  write("Cargo.toml",document);
  const result=Bun.spawnSync([executable!,"--repo",root,"limits","Cargo.toml","--json"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(accepted?0:1);
  const rows=JSON.parse(result.stdout.toString()).rows;
  expect(rows.map((row:{code:string})=>row.code)).toEqual(accepted?[]:["manifest"]);
 }
});

test.skipIf(!executable||!output||process.platform==="win32")("native watcher reads every retained segment of the first arriving origin",async()=>{
 const root=mkdtempSync(join(output!,"first-origin-")),write=prepare(root),sample=watchFixture,store=join(root,"store");
 const origin="store/v1/origins/"+sample.origin,at=Date.now()-6000;
 for(const path of [sample.selected,sample.stale])write(path,sample.active);
 mkdirSync(store);write(".cache/f/machine.json",JSON.stringify({originId:sample.origin,storeRoot:store}));
 const child=Bun.spawn([executable!,"--repo",root,"limits","--watch"],{cwd:root,env:{...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,SEMIO_FLEET_STORE_ROOT:store},stdout:"pipe",stderr:"pipe"});
 const terminal=child.stdout.getReader();
 try{
  let text="";
  while(!text.includes(sample.origin)){
   const result=await terminal.read();if(result.done)break;text+=new TextDecoder().decode(result.value);
  }
  expect(text).toContain(sample.origin);
  for(const [index,path] of [sample.selected,sample.stale].entries())write("arriving/segments/"+String(index+1).padStart(12,"0")+".jsonl",JSON.stringify({hlc:at+"-0-"+sample.origin,path,operation:"put"})+"\n");
  mkdirSync(join(root,dirname(origin)),{recursive:true});renameSync(join(root,"arriving"),join(root,origin));
  const publication=join(root,origin,"limits.json");
  for(let i=0;i<80&&!existsSync(publication);i++)await Bun.sleep(100);
  expect(JSON.parse(readFileSync(publication,"utf8")).paths).toBe(2);
 }finally{child.kill("SIGINT");await child.exited;terminal.releaseLock();rmSync(root,{recursive:true,force:true});}
},15000);

test("limits measures authored closure around unqualified compiler outputs",async()=>{
 const root=mkdtempSync(join(output??process.env.SEMIO_LIMITS_TEST_DIRECTORY??tmpdir(),"generated-closure-")),write=prepare(root);
 try{
  for(const [path,data] of Object.entries(generatedFixture.files))write(path,data);
  using database=new Database(":memory:");
  const oracle=database.query<{lines:number},[string]>("SELECT SUM(LENGTH(value)-LENGTH(REPLACE(value,char(10),''))+1) AS lines FROM json_each(?)");
  const inputs=generatedFixture.authored.map(path=>readFileSync(join(root,path),"utf8"));
  expect(oracle.get(JSON.stringify(inputs))?.lines).toBe(generatedFixture.expected.value);
  const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,OUT_DIR:join(root,"output")};
  const selection=generatedFixture.selection;
  const reads:string[]=[];
  const run=async()=>{
   const lines:string[]=[];
   const code=await runLimitsCliV1(root,selection,environment,line=>lines.push(line),{directory:root,check:{peaks:new Map(),read:async path=>{
    reads.push(path);
    try{return readFileSync(path);}catch{return null;}
   }}});
   const report=JSON.parse(lines.join("\n"));
   return {code,row:report.rows.find((row:{kind:string;subject:string})=>row.kind==="crate"&&row.subject===generatedFixture.crate)};
  };
  const native=()=>{
   const result=Bun.spawnSync([executable!,"--repo",root,"limits",...selection],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
   const report=JSON.parse(result.stdout.toString());
   return {code:result.exitCode,row:report.rows.find((row:{kind:string;subject:string})=>row.kind==="crate"&&row.subject===generatedFixture.crate)};
  };
  const observed=await run(),expected=generatedFixture.expected;
  expect(observed).toMatchObject({code:1,row:{limit:expected.limit,value:expected.value,status:expected.status,detail:{unit:expected.unit}}});
  expect(reads.every(path=>!path.startsWith(join(root,"output")))).toBe(true);
  if(executable&&output)expect(native()).toEqual(observed);
  const crate=limitsReadCrateV1(root,selection[0]!)!;
  await expect(limitsAdmitCratesV1(root,[crate])).resolves.toBeUndefined();
  const control=new AbortController();
  await expect(limitsMeasureCrateV1(root,crate,{signal:control.signal,read:async path=>{
   const bytes=readFileSync(path);
   control.abort();
   return bytes;
  }})).rejects.toMatchObject({name:"AbortError"});
  for(const invalid of generatedFixture.invalid){
   write("sample/src/lib.rs",invalid);
   const rejected=await run();
   expect(rejected).toEqual({code:0,row:undefined});
   if(executable&&output)expect(native()).toEqual(rejected);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("limits chooses the highest pressure from exact compiler unit ceilings",async()=>{
 const root=mkdtempSync(join(output??process.env.SEMIO_LIMITS_TEST_DIRECTORY??tmpdir(),"unit-cap-")),write=prepare(root);
 try{
  const sample=unitCeilings,folder=dirname(sample.manifest),relative=(path:string)=>folder+"/"+path;
  const options=sample.targets.map(target=>{
   const header=target.kind==="library"?"[lib]":target.kind==="test"?"[[test]]":"[[bin]]";
   return `${header}\nname = "${target.name}"\npath = "${target.path}"\n`;
  });
  const manifest=`[package]\nname = "${sample.package}"\nversion = "0.1.0"\nedition = "2021"\n`;
  const lock=(name:string)=>`version = 4\n\n[[package]]\nname = "${name}"\nversion = "0.1.0"\n`;
  write(relative("Cargo.lock"),lock(sample.package));
  const installTarget=(target:typeof sample.targets[number])=>{
   const artifact=relative(target.path),files=[artifact];
   const mounts=Array.from({length:target.modules},(_,index)=>{
    const name=target.path.split("/").at(-1)!.replace(".rs","")+index;
    const file=relative("src/parts/"+name+".rs");
    write(file,"// authored module\n");files.push(file);
    return (target.cfg?`#[cfg(target_arch = "${target.cfg}")]\n`:"")+`#[path = "parts/${name}.rs"]\nmod ${name};\n`;
   });
   write(artifact,"// authored line\n".repeat(target.lines)+(target.padding?"// "+"x".repeat(target.padding)+"\n":"")+mounts.join(""));
   return {artifact,files};
  };
  const built=sample.targets.map(installTarget);
  using database=new Database(":memory:");
  const oracle=database.query<{lines:number;files:number;bytes:number},[string]>(
   "SELECT COUNT(*) AS files, SUM(LENGTH(value)-LENGTH(REPLACE(value,char(10),''))+1) AS lines, SUM(LENGTH(CAST(value AS BLOB))) AS bytes FROM json_each(?)");
  const totals=built.map(({files})=>oracle.get(JSON.stringify(files.map(file=>readFileSync(join(root,file),"utf8"))))!);
  for(const [index,count] of [[1,"lines"],[2,"files"],[3,"bytes"]] as const){
   expect(totals[0]![count]).toBeGreaterThan(totals[index]![count]);
   expect(totals[index]![count]).toBeGreaterThan(sample.fallback[count]);
  }
  const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root};
  const axes=["source-files","source-bytes","crate"];
  const select=(report:{rows:{kind:string;value:number;limit:number;detail?:{unit?:string;set?:string}}[]})=>
   report.rows.filter(row=>axes.includes(row.kind)).map(row=>[row.kind,row.value,row.limit,row.detail?.unit,row.detail?.set]);
  const check=async(indices:readonly number[],expected:readonly unknown[][],owned="")=>{
   write(sample.manifest,manifest+"\n"+indices.map(index=>options[index]).join("\n")+owned);
   const args=[sample.manifest,"--json"],lines:string[]=[];
   await runLimitsCliV1(root,args,environment,line=>lines.push(line),{directory:root,check:{peaks:new Map()}});
   expect(select(JSON.parse(lines.join("\n")))).toEqual(expected);
   if(executable&&output){
    const native=Bun.spawnSync([executable,"--repo",root,"limits",...args],{cwd:root,env:environment,stdout:"pipe",stderr:"pipe"});
    expect(select(JSON.parse(native.stdout.toString()))).toEqual(expected);
   }
  };
  const [big,lines,files,bytes,test]=totals;
  const mixed=[["source-bytes",bytes!.bytes,sample.fallback.bytes,built[3]!.artifact,"host"],["source-files",files!.files,sample.fallback.files,built[2]!.artifact,"wasm32"],["crate",lines!.lines,sample.fallback.lines,built[1]!.artifact,"host"]];
  mixed.sort((a,b)=>Number(b[1])/Number(b[2])-Number(a[1])/Number(a[2]));
  await check([0,1,2,3],mixed);
  await check([0,4],[["crate",test!.lines,sample.testLinesLimit,built[4]!.artifact,"host"]]);
  await check([0],[["crate",big!.lines,5000,built[0]!.artifact,"host"]],"\n[package.metadata.semio.rust-source-boundary]\nmaxActiveLines = 5000\n");
 }finally{rmSync(root,{recursive:true,force:true});}
});
