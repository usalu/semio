import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),[binary,area]=process.argv.slice(2);
if(!binary||!area)throw Error("Candidate binary and ticket work directory are required.");
const u="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const command=join(root,u,"⌨️command/🟦️.ts");
const {runUnitsCommandV1}=await import(pathToFileURL(command).href);
const initial=["run","--for=wit","--only=wit:semio:jcoprobe@0.1.0","--json"];
const files=["🧰️framework/🛍️products/💻️os/🧪️testing/🧩️jcoprobe/👽️guest/📦️packages/🦀️rust/🧬️schema/📜️world.wit"];
const nativeEnv={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1"};
const env={...nativeEnv,SEMIO_BUILD_WORKERS:"off"};
mkdirSync(area,{recursive:true});
const same=(result:any)=>({...result,units:result.units.map((unit:any)=>({...unit,milliseconds:0}))});
let previous:any;
const samples:number[]=[];
for(let index=0;index<Number(process.env.SEMIO_WIT_SAMPLES??3);index++){
 const start=performance.now();
 const result=Bun.spawnSync([binary,"units",...initial,"--receipts",join(area,"native")],{cwd:root,env:nativeEnv,stdout:"pipe",stderr:"pipe",timeout:40000});
 samples.push(Math.round(performance.now()-start));
 writeFileSync(join(area,"native-"+index+".log"),result.stderr.toString());
 if(result.exitCode!==0||!result.stderr.toString().includes("units.native-wit-run.served"))throw Error(result.stderr.toString());
 const actual=JSON.parse(result.stdout.toString());
 const output:string[]=[];
 await runUnitsCommandV1(root,[...initial,"--receipts",join(area,"reference")],{
  write:(line:string)=>output.push(line),progress:async()=>{},check:()=>{},signal:new AbortController().signal,
  language:(language:string)=>language??"en",files:async()=>files,run:async()=>{throw Error("WIT has no external action");},
 });
 if(JSON.stringify(same(actual))!==JSON.stringify(same(JSON.parse(output.at(-1)!))))throw Error("Retained result differs");
 if(index===0&&actual.ran!==1||index>0&&actual.hit!==1)throw Error("Wrong cache result");
 previous=actual;
}
console.log(JSON.stringify({nativeMilliseconds:samples,referenceFiles:files.length,referenceEngineParity:true,result:previous}));
if(process.env.SEMIO_WIT_TRY_RETAINED_PUBLIC==="1"){
 const start=performance.now();
 const retained=Bun.spawnSync([binary,"units",...initial,"--receipts",join(area,"reference")],{cwd:root,env,stdout:"pipe",stderr:"pipe",timeout:45000});
 writeFileSync(join(area,"retained-public.log"),retained.stderr.toString());
 if(retained.exitCode===0&&JSON.stringify(same(previous))!==JSON.stringify(same(JSON.parse(retained.stdout.toString()))))
  throw Error("Retained public result differs");
 console.log(JSON.stringify({retainedExit:retained.exitCode,retainedMilliseconds:Math.round(performance.now()-start),retainedSignal:retained.signalCode}));
}
