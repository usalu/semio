import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,realpathSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const [worker,program,area,mode]=process.argv.slice(2);
if(!worker||!program||!area)throw Error("Expected the Rust action runner, SDK path and owned directory");
const repository=process.cwd(),sdk=realpathSync(program);
const domain=join(repository,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units");
const {planDotnetUnitsV1,dotnetUnitExecutorV1}=await import(join(domain,"🔷️dotnet/🟦️.ts"));
const {readUnitsPolicyV1}=await import(join(domain,"🕸️graph/🟦️.ts"));
const {unitTargetNameV1}=await import(join(domain,"🏗️emit/🟦️.ts"));
const fixture=JSON.parse(readFileSync(join(domain,"🔷️dotnet/🏃️execution/🧪️tests/🔣️.json"),"utf8"));
const sdkPin=JSON.parse(readFileSync(join(repository,"global.json"),"utf8")).sdk.version;
const policy=readUnitsPolicyV1(JSON.parse(readFileSync(join(domain,"🔣️.json"),"utf8")));
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const tracked=mode==="tracked", root=tracked?repository:join(area,"source");
const files=tracked?[
 "global.json","Directory.Build.props",
 "🧰️framework/🔨️modules/🖱️ui/🎨️styling/📦️packages/🔷️dotnet/🔷️.csproj",
 "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎨️palette/🔷️.cs",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🔷️dotnet/🧪️Semio.Repo.Test.csproj",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🔷️dotnet/packages.lock.json",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🔷️.cs",
]:Object.keys(fixture.files);
if(!tracked){
 put(join(area,"Directory.Build.props"),fixture.ambientProps);
 for(const [name,text] of Object.entries(fixture.files))put(join(root,name),String(text));
}
const env:NodeJS.ProcessEnv={...process.env,DOTNET_CLI_TELEMETRY_OPTOUT:"1",DOTNET_NOLOGO:"1",MSBUILDDISABLENODEREUSE:"1",NUGET_PACKAGES:join(area,"nuget")};
if(!tracked&&mode!=="standard"){const scratch=join(area,"tmp");env.TMPDIR=scratch;mkdirSync(scratch,{recursive:true});}
const original=tracked?new Map(files.map(name=>[name,digest(readFileSync(join(root,name)))])):new Map();
const {graph}=planDotnetUnitsV1({files,read:(name:string)=>readFileSync(join(root,name),"utf8")},{policy,toolchain:"dotnet "+sdkPin});
if(graph.units.length!==(tracked?2:1)||graph.units.some((unit:any)=>unit.dependencies.length))throw Error(JSON.stringify(graph));

async function capture(argv:string[],cwd:string,label:string,extra:Record<string,string>={}){
 const begin=performance.now();
 const child=Bun.spawn(argv,{cwd,env:{...env,...extra},stdout:"pipe",stderr:"pipe",timeout:120_000});
 const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 put(join(area,label+".log"),stdout+stderr);
 return {code,output:stdout+stderr,milliseconds:Math.round(performance.now()-begin)};
}

let lastInterface="",lastOutput="";
const cases=tracked?[{name:"tracked"}]:[{name:"cold"},...fixture.edits];
for(const row of cases){
 if(row.contents)put(join(root,"lib/Greeter.cs"),row.contents);
 for(const unit of graph.units){
  const name=unitTargetNameV1(unit.id),spec=join(area,name+".json"),store=join(area,row.name,"native");
  put(spec,JSON.stringify(unit));
  const native=await capture([worker,repository,sdk,"units","exec","--root",root,"--spec",spec,"--out-root",store],repository,row.name+"-"+name+"-native");
  if(native.code!==0)throw Error(JSON.stringify({unit:unit.id,status:native.code,output:native.output}));
  const result=JSON.parse(readFileSync(join(store,name,"out.json"),"utf8")),reference=JSON.parse(readFileSync(join(store,name,"iface.json"),"utf8"));
  if(!result.ok)throw Error(JSON.stringify(result));
  if(lastInterface&&typeof row.stableInterface==="boolean"&&(reference.interface===lastInterface)!==row.stableInterface)throw Error(JSON.stringify(reference));
  if(lastOutput&&!tracked&&result.outputs===lastOutput)throw Error("The .NET body edit did not change the assembly");
  lastInterface=reference.interface;lastOutput=result.outputs;
  let retainedMilliseconds:number|undefined;
  if(!tracked){
   const retained=await dotnetUnitExecutorV1({workspace:root,outputRoot:join(area,row.name,"retained"),
    run:async (argv:string[],options:{cwd:string;env:Record<string,string>})=>{
     const run=await capture([sdk,...argv.slice(1)],options.cwd,row.name+"-"+name+"-retained",options.env);
     retainedMilliseconds=run.milliseconds;
     return run;
    }})({unit,key:result.key,dependencies:[],signal:new AbortController().signal});
   if(!retained.ok||retained.outputs!==result.outputs||retained.interface!==reference.interface)throw Error(JSON.stringify({retained,result,reference}));
  }
  console.log(JSON.stringify({case:row.name,unit:unit.id,nativeMilliseconds:native.milliseconds,retainedMilliseconds,output:result.outputs,interface:reference.interface}));
 }
}
for(const [name,sha] of original)if(digest(readFileSync(join(root,name)))!==sha)throw Error("Action changed tracked input "+name);
