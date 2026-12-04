import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),[binary,area]=process.argv.slice(2);
if(!binary||!area)throw Error("Native Rust DAG oracle and owned artifact directory required");
const domain="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const source=join(area,"s");
const {runUnitsCommandV1}=await import(pathToFileURL(join(root,domain,"⌨️command/🟦️.ts")).href);
const fixture=JSON.parse(readFileSync(join(domain,"🐹️go/🏃️execution/🧪️tests/🔁️run.json"),"utf8"));
const inventory=Bun.spawnSync(["repo","tools","list","--json"],{stdout:"pipe",stderr:"pipe"});
if(inventory.exitCode!==0)throw Error(inventory.stderr.toString());
const compiler=JSON.parse(inventory.stdout.toString()).find((row:any)=>row.id==="go").command;
const run=(argv:string[],cwd=root,overrides:Record<string,string>={})=>Bun.spawnSync([compiler,...argv],{
 cwd,env:{...process.env,GOENV:"off",GOTOOLCHAIN:"local",GOWORK:"off",CGO_ENABLED:"0",...overrides},stdout:"pipe",stderr:"pipe",timeout:30000,
});
const version=run(["version"]).stdout.toString().trim();
const [goos,goarch]=version.split(" ").at(-1)!.split("/");
const goMinor=Number(version.split(" ")[2]!.split(".")[1]);
const write=(name:string,text:string)=>{mkdirSync(dirname(name),{recursive:true});writeFileSync(name,text);};
const names=Object.keys(fixture.files);
const request=join(area,"request.json");
write(request,JSON.stringify({files:names,context:{goos,goarch,goMinor,cgo:false,tags:[]},toolchain:version,replacements:[]}));
for(const [name,text] of Object.entries(fixture.files))write(join(source,name),text as string);
const stable=(result:any)=>({...result,units:result.units.map((unit:any)=>({...unit,milliseconds:0}))});
let reference="";
const ports={write:(text:string)=>{reference=text;},progress:async()=>{},check:()=>{},signal:new AbortController().signal,
 language:(lang?:string)=>lang??"en",files:async()=>names,run:async(argv:string[], options:{cwd:string;env:Record<string,string>})=>{
 const result=run(argv.slice(1),options.cwd,options.env);
 return {code:result.exitCode,output:result.stdout.toString()+result.stderr.toString()};
}};
const phases=["cold","warm","consumer","body","interface","failed"],stats=[];
for(const [index,name] of phases.entries()){
 if(index>=2)write(join(source,index===2?"use/use.go":"model/model.go"),fixture[name]);
 const started=performance.now(),cohort=index===0?"2":"1";
 const native=Bun.spawnSync([binary,area,compiler,request,cohort],{stdout:"pipe",stderr:"pipe"});
 if(native.exitCode!==0)throw Error(native.stderr.toString()+"\n"+native.stdout.toString());
 const elapsed=Math.round(performance.now()-started);
 const result=JSON.parse(native.stdout.toString()),[peak,calls]=native.stderr.toString().trim().split(" ").map(Number);
 if(JSON.stringify(result.units.map((row:any)=>row.status))!==JSON.stringify(fixture.statuses[index]))
  throw Error(JSON.stringify({name,result}));
 if(peak>Number(cohort)||peak!==(index===0?2:index===1?0:1))throw Error(JSON.stringify({name,peak,calls}));
 if(index===3&&result.cutoff!==1)throw Error("Go implementation-only edit lacked early cutoff");
 await runUnitsCommandV1(root,["run","--for=go","--root",source,"--receipts",join(area,"r"),"--json"],ports).catch(error=>{
  if(index!==5)throw error;
 });
 const retained=JSON.parse(reference);
 if(JSON.stringify(stable(result))!==JSON.stringify(stable(retained)))throw Error(JSON.stringify({name,result,retained}));
 for(const row of result.units){
  if(row.key===null)continue;
  const reader=(mode:string)=>{
    const value=JSON.parse(readFileSync(join(area,mode,"receipts",row.key.slice(0,2),row.key+".json"),"utf8"));
    return {...value,milliseconds:0};
  };
  if(JSON.stringify(reader("n"))!==JSON.stringify(reader("r")))throw Error(JSON.stringify({name,unit:row.id}));
 }
 stats.push({phase:name,elapsed,peak,calls,cutoff:result.cutoff});
}
console.log(JSON.stringify({version,stats,receiptParity:true}));
