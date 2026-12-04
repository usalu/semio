import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),[binary,area]=process.argv.slice(2);
if(!binary||!area)throw Error("Candidate executable and owned artifact directory are required.");
const u="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const source=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🗣️languages/🧪️tests/🧫️fixtures");
const sourceFile="🐍️sample.py";
const from=(name:string)=>import(pathToFileURL(join(root,u,name)).href);
const {planPythonUnitsV1}=await from("🐍️python/🟦️.ts");
const {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1}=await from("🕸️graph/🟦️.ts");
const {unitSpecsV1,unitTargetNameV1}=await from("🏗️emit/🟦️.ts");
const policy=readUnitsPolicyV1(JSON.parse(readFileSync(join(root,u,"🔣️.json"),"utf8")));
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
const registered=Bun.spawnSync([binary,"tools","exec","--light","python","--","-c","import sys; print(sys.executable)"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
if(registered.exitCode!==0)throw Error(registered.stderr.toString());
const interpreter=registered.stdout.toString().trim();
const version=Bun.spawnSync([interpreter,"--version"],{stdout:"pipe",stderr:"pipe"});
if(version.exitCode!==0)throw Error(version.stderr.toString());
const graph=readUnitGraphV1(planPythonUnitsV1({files:[sourceFile],read:(name:string)=>readFileSync(join(source,name),"utf8")},
  {policy,roots:[""],pins:{},toolchain:version.stdout.toString().trim()}).graph);
mkdirSync(area,{recursive:true});
const spec=Object.entries(unitSpecsV1(planUnitsV1(graph),area))[0]! as [string,string];
writeFileSync(...spec);
const samples:Record<string,number[]>={native:[],standalone:[]};
for(let index=0;index<3;index++)for(const mode of ["native","standalone"] as const){
 const start=performance.now(),out=join(area,mode);
 const command=mode==="native"?[binary,"units","exec"]:[process.execPath,join(root,u,"⌨️command/📜️script.ts"),"exec"];
 const result=Bun.spawnSync([...command,"--root",source,"--spec",spec[0],"--out-root",out],{
  cwd:root,env:mode==="native"?env:{...env,PATH:dirname(interpreter)+(process.platform==="win32"?";":":")+process.env.PATH},
  stdout:"pipe",stderr:"pipe",timeout:10000,
 });
 samples[mode]!.push(Math.round(performance.now()-start));
 writeFileSync(join(area,mode+index+".log"),result.stderr.toString());
 if(result.exitCode!==0)throw Error(result.stderr.toString()+"\n"+result.stdout.toString());
 if((mode==="native")!==result.stderr.toString().includes("units.native-python-exec.served"))throw Error("Wrong measured route.");
}
const name=unitTargetNameV1(graph.units[0]!.id);
for(const filename of ["out.json","iface.json"]){
 const read=(mode:string)=>readFileSync(join(area,mode,name,filename),"utf8");
 if(read("native")!==read("standalone"))throw Error("Receipt differs: "+filename);
}
console.log(JSON.stringify({toolchain:version.stdout.toString().trim(),samples,unit:graph.units[0]!.id,byteParity:true}));
if(process.env.SEMIO_PYTHON_RETAINED_PUBLIC==="1"){
 const start=performance.now();
 const result=Bun.spawnSync([binary,"units","exec","--root",source,"--spec",spec[0],"--out-root",join(area,"retained")],
  {cwd:root,env:{...env,SEMIO_BUILD_WORKERS:"off"},stdout:"pipe",stderr:"pipe",timeout:30000});
 writeFileSync(join(area,"retained-public.log"),result.stderr.toString());
 if(result.exitCode===0){
  for(const filename of ["out.json","iface.json"])
   if(readFileSync(join(area,"native",name,filename),"utf8")!==readFileSync(join(area,"retained",name,filename),"utf8"))
    throw Error("Public retained receipt differs: "+filename);
 }
 console.log(JSON.stringify({retainedExit:result.exitCode,retainedMilliseconds:Math.round(performance.now()-start),retainedSignal:result.signalCode}));
}
