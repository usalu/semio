import {expect, test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {unitSpecsV1,unitTargetNameV1} from "../../../🏗️emit/🟦️.ts";
import {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import {planGoUnitsV1} from "../../🟦️.ts";
import {runUnitsCommandV1,type UnitsCommandPortsV1} from "../../../⌨️command/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import dag from "./🔁️run.json" with {type:"json"};

const candidate=process.env.SEMIO_UNITS_TEST_REPO,artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;
const root=(()=>{
 let directory=import.meta.dir;
 while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);
 return realpathSync(directory);
})();
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
const write=(path:string,text:string|Uint8Array)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
function oracle(){
 const list=Bun.spawnSync([candidate!,"tools","list","--json"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
 expect(list.exitCode,list.stderr.toString()).toBe(0);
 const executable=JSON.parse(list.stdout.toString()).find((row:{id:string})=>row.id==="go")?.command;
 expect(executable).toBeString();
 const run=(argv:string[],cwd=root,overrides:Readonly<Record<string,string>>={})=>Bun.spawnSync([executable,...argv],{
   cwd,env:{...env,GOENV:"off",GOTOOLCHAIN:"local",GOWORK:"off",...overrides},stdout:"pipe",stderr:"pipe",timeout:30000,
 });
 const version=run(["version"]).stdout.toString().trim();
 expect(version).toMatch(/^go version go/);
 const [goos,goarch]=version.split(" ").at(-1)!.split("/") as [string,string];
 const goMinor=Number(version.split(" ")[2]!.split(".")[1]);
 const ports:UnitsCommandPortsV1={
   write:()=>{},progress:async()=>{},check:()=>{},signal:new AbortController().signal,language:language=>language??"en",
   files:async()=>{throw Error("Go exec does not inventory Git");},
   run:async(argv,options)=>{
     const response=run([...argv.slice(1)],options.cwd,options.env);
     return {code:response.exitCode,output:response.stdout.toString()+response.stderr.toString()};
   },
 };
 return {version,context:{goos,goarch,goMinor,cgo:false,tags:[]},run,ports};
}

test.skipIf(!candidate||!artifacts)("public artifact-backed Go units use admitted compiler and match retained receipts",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "go-act-")),source=join(area,"s");
 try{
  const go=oracle();
  for(const [name,text] of Object.entries(fixture.files))write(join(source,name),text);
  const files=Object.keys(fixture.files);
  const graph=readUnitGraphV1(planGoUnitsV1({files,read:name=>readFileSync(join(source,name),"utf8")},
   {policy:readUnitsPolicyV1(policy),context:go.context,toolchain:go.version,tests:false}).graph);
  expect(graph.units.map(unit=>unit.id)).toEqual(fixture.units);
  const specs=join(area,"sp");
  for(const [name,text] of Object.entries(unitSpecsV1(planUnitsV1(graph),specs)))write(name,text);
  const native=join(area,"n"),retained=join(area,"r"),timing:number[]=[];
  for(const id of fixture.units){
   const name=unitTargetNameV1(id);
   const common=["--root",source,"--spec",join(specs,name+".json"),"--language=de"];
   const started=performance.now();
   const proc=Bun.spawn([candidate!,"units","exec",...common,"--out-root",native],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
   const [status,stdout,stderr]=await Promise.all([proc.exited,new Response(proc.stdout).text(),new Response(proc.stderr).text()]);
   timing.push(Math.round(performance.now()-started));
   expect(status,stderr+"\n"+stdout).toBe(0);
   expect(stdout).toContain(id+": gebaut");
   expect(stderr).toContain("units.native-go-exec.served");
   expect(stderr).toMatch(/\[capacity\].*(admitted|zugelassen).*command/u);
   await runUnitsCommandV1(root,["exec",...common,"--out-root",retained],go.ports);
   for(const file of ["out.json","iface.json"])expect(readFileSync(join(native,name,file),"utf8")).toBe(readFileSync(join(retained,name,file),"utf8"));
   const receipt=JSON.parse(readFileSync(join(native,name,"iface.json"),"utf8"));
   const artifact=JSON.parse(receipt.artifact);
   const archivePath=join(area,name+".x");
   write(archivePath,Buffer.from(artifact.files[id.slice(3)],"base64"));
   const listed=go.run(["tool","pack","t",archivePath]);
   expect(listed.exitCode,listed.stderr.toString()).toBe(0);
   expect(listed.stdout.toString().trim().split(/\s+/)).toEqual(fixture.archiveMembers);
  }
  console.log(JSON.stringify({toolchain:go.version,milliseconds:timing,receiptBytes:"equal"}));
 }finally{rmSync(area,{force:true,recursive:true});}
},770000);

test.skipIf(!candidate||!artifacts||process.platform==="win32")("SIGTERM during native Go compiler admission preserves prior receipts",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "go-stop-")),source=join(area,"s");
 try{
  const go=oracle();
  for(const [name,text] of Object.entries(fixture.files))write(join(source,name),text);
  const files=Object.keys(fixture.files),id=fixture.units[0]!;
  const graph=readUnitGraphV1(planGoUnitsV1({files,read:name=>readFileSync(join(source,name),"utf8")},
   {policy:readUnitsPolicyV1(policy),context:go.context,toolchain:go.version,tests:false}).graph);
  const specs=join(area,"sp");
  for(const [name,text] of Object.entries(unitSpecsV1(planUnitsV1(graph),specs)))write(name,text);
  const out=join(area,"out.json"),iface=join(area,"iface.json");
  write(out,"previous output");write(iface,"previous interface");
  const child=Bun.spawn([candidate!,"units","exec","--root",source,"--spec",join(specs,unitTargetNameV1(id)+".json"),
    "--out",out,"--iface",iface],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  const reader=child.stderr.getReader(),decoder=new TextDecoder();
  let diagnostics="";
  await Promise.race([
   (async()=>{while(!diagnostics.includes("units.native-go-exec.registered-tool")){const row=await reader.read();
    if(row.done)break;diagnostics+=decoder.decode(row.value,{stream:true});}})(),
   Bun.sleep(4000),
  ]);
  child.kill("SIGTERM");
  expect(await child.exited,diagnostics).toBe(130);
  expect(diagnostics).toContain("units.native-go-exec.registered-tool");
  expect(readFileSync(out,"utf8")).toBe("previous output");
  expect(readFileSync(iface,"utf8")).toBe("previous interface");
 }finally{rmSync(area,{force:true,recursive:true});}
},15000);

test.skipIf(!candidate||!artifacts)("Go DAG receipts replay interface archives and preserve interface-only invalidation",async()=>{
 const area=mkdtempSync(join(realpathSync(artifacts!), "go-dag-")),source=join(area,"s"),store=join(area,"r");
 try{
  const go=oracle();
  for(const [name,text] of Object.entries(dag.files))write(join(source,name),text);
  const files=Object.keys(dag.files);
  const revisions=[undefined,undefined,dag.consumer,dag.body,dag.interface,dag.failed];
  let result="";
  const ports:UnitsCommandPortsV1={...go.ports,files:async()=>files,write:line=>{result=line;}};
  for(const [index,body] of revisions.entries()){
   if(body!==undefined)write(join(source,index===2?"use/use.go":"model/model.go"),body);
   const command=["run","--for=go","--root",source,"--receipts",store,"--concurrency=2","--json"];
   if(index===5)await expect(runUnitsCommandV1(root,command,ports)).rejects.toThrow();
   else await runUnitsCommandV1(root,command,ports);
   const value=JSON.parse(result);
   expect(value.units.map((unit:{id:string})=>unit.id)).toEqual(dag.units);
   expect(value.units.map((unit:{status:string})=>unit.status)).toEqual(dag.statuses[index]);
   if(index===3)expect(value.cutoff).toBe(1);
   if(index===1||index===2||index===4){
    const row=value.units[2],receipt=JSON.parse(readFileSync(join(store,"receipts",row.key.slice(0,2),row.key+".json"),"utf8"));
    const artifacts=JSON.parse(receipt.artifact);
    expect(Object.keys(artifacts.files)).toEqual([dag.units[0]!.slice(3),dag.units[2]!.slice(3)]);
   }
  }
 }finally{rmSync(area,{force:true,recursive:true});}
},30000);
