import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),[binary,area]=process.argv.slice(2);
if(!binary||!area)throw Error("Candidate executable and owned artifact directory are required.");
const u="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const source=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🗣️languages/🧪️tests/🧫️fixtures");
const sourceFile="🐍️sample.py";
const from=(name:string)=>import(pathToFileURL(join(root,u,name)).href);
const {runUnitsCommandV1}=await from("⌨️command/🟦️.ts");
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
const registered=Bun.spawnSync([binary,"tools","exec","--light","python","--","-c","import sys; print(sys.executable)"],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
if(registered.exitCode!==0)throw Error(registered.stderr.toString());
const interpreter=registered.stdout.toString().trim();
const common=["run","--for=python","--root",source,"--only=python:file:"+sourceFile,"--json"];
mkdirSync(area,{recursive:true});
const stable=(result:any)=>({...result,units:result.units.map((unit:any)=>({...unit,milliseconds:0}))});
const samples:Record<string,number[]>={native:[],retainedEngine:[]};
for(let index=0;index<4;index++){
 const start=performance.now();
 const result=Bun.spawnSync([binary,"units",...common,"--receipts",join(area,"native")],{
  cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:10000,
 });
 samples.native!.push(Math.round(performance.now()-start));
 const stderr=result.stderr.toString();
 writeFileSync(join(area,"native"+index+".log"),stderr);
 if(result.exitCode!==0||!stderr.includes("units.native-python-run.served"))throw Error(stderr);
 if((index===0)!==stderr.includes("compiler-running"))throw Error("Unexpected native compiler invocation.");
 const observed=JSON.parse(result.stdout.toString());
 const output:string[]=[];
 const began=performance.now();
 await runUnitsCommandV1(root,[...common,"--receipts",join(area,"reference")],{
  write:(line:string)=>output.push(line),progress:async()=>{},check:()=>{},signal:new AbortController().signal,
  language:(language:string)=>language??"en",files:async()=>[sourceFile],
  run:async(argv:string[],options:{cwd:string;env:Record<string,string>})=>{
   const completed=Bun.spawnSync([interpreter,...argv.slice(1)],{
    cwd:options.cwd,env:{...process.env,...options.env},stdout:"pipe",stderr:"pipe",timeout:10000,
   });
   return {code:completed.exitCode,output:completed.stdout.toString()+completed.stderr.toString()};
  },
 });
 samples.retainedEngine!.push(Math.round(performance.now()-began));
 const retained=JSON.parse(output.at(-1)!);
 if(JSON.stringify(stable(observed))!==JSON.stringify(stable(retained)))throw Error("Retained result differs");
 if(index===0&&observed.ran!==1||index>0&&observed.hit!==1)throw Error("Unexpected receipt status.");
}
console.log(JSON.stringify({samples,tracked:sourceFile,receiptParity:true}));
