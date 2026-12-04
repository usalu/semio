import {existsSync, mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {basename, dirname, join} from "node:path";

const [native,retained,area,mode]=process.argv.slice(2);
if(!native||!retained||!area)throw Error("Expected both frontends and the owned proof directory");
const repository=process.cwd();
if(mode==="all"){
 for(const scenario of ["fixture","tracked"]){
  const child=Bun.spawn([process.execPath,import.meta.path,native,retained,join(area,scenario==="fixture"?"f":"t"),scenario],
   {cwd:repository,env:process.env,stdout:"inherit",stderr:"inherit"});
  const code=await child.exited;
  if(code)process.exit(code);
 }
 process.exit(0);
}
const domain=join(repository,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units");
const {unitTargetNameV1}=await import(join(domain,"🏗️emit/🟦️.ts"));
const fixture=JSON.parse(readFileSync(join(domain,"🔷️dotnet/🏃️execution/🧪️tests/🔣️.json"),"utf8"));
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
const tracked=mode==="tracked", root=tracked?repository:join(area,"source");
if(!tracked){
 put(join(area,"Directory.Build.props"),fixture.ambientProps);
 for(const [name,text] of Object.entries(fixture.files))put(join(root,name),String(text));
}
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_SOURCE_SNAPSHOT_MODE:"off",
 DOTNET_CLI_TELEMETRY_OPTOUT:"1",DOTNET_NOLOGO:"1",NUGET_PACKAGES:join(area,"nuget")};

async function command(binary:string,args:string[],label:string){
 const begin=performance.now();
 const child=Bun.spawn([binary,...args],{cwd:repository,env:{...env,SEMIO_TOOL_REPO:binary},stdout:"pipe",stderr:"pipe",timeout:360_000});
 const [code,output,error]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 put(join(area,label+".log"),error);
 return {code,output,error,milliseconds:Math.round(performance.now()-begin)};
}

const planned=await command(native,["units","plan","--for=dotnet","--root",root,"--json"],"plan");
if(planned.code!==0)throw Error(planned.error);
const units=JSON.parse(planned.output).units.filter((unit:{id:string;dependencies:unknown[]})=>
 tracked?unit.dependencies.length===0&&["🧪️Semio.Repo.Test","🔷️"].includes(basename(unit.id)):unit.id===fixture.unit);
if(units.length!==(tracked?2:1)||units.some((unit:any)=>unit.toolchain.id!=="dotnet 8.0.421"||unit.sources.length!==1))throw Error(planned.output);
if(tracked&&!units.some((unit:any)=>unit.sources[0].endsWith("/🎨️palette/🔷️.cs")))throw Error(planned.output);
for(const unit of units)put(join(area,"spec",unitTargetNameV1(unit.id)+".json"),JSON.stringify(unit));

if(mode==="cancel"){
 const spec=join(area,"spec",unitTargetNameV1(units[0].id)+".json"),out=join(area,"out");
 const child=Bun.spawn([native,"units","exec","--root",root,"--spec",spec,"--out-root",out],{
  cwd:repository,env:{...env,SEMIO_TOOL_REPO:native},stdout:"pipe",stderr:"pipe",timeout:20_000});
 const output=new Response(child.stdout).text(), decoder=new TextDecoder();
 let error="",interrupted=0;
 for await(const chunk of child.stderr){
  error+=decoder.decode(chunk,{stream:true});
  if(!interrupted&&error.includes("units.native-dotnet-exec.registered-tool")){
   interrupted=performance.now();
   child.kill("SIGINT");
  }
 }
 const code=await child.exited,milliseconds=Math.round(performance.now()-interrupted);
 put(join(area,"cancel.log"),error);
 if(code!==130||!interrupted||await output||existsSync(out))throw Error(error);
 console.log(JSON.stringify({proof:"cancellation",code,milliseconds}));
 process.exit(0);
}

const cases=tracked?[{name:"tracked"}]:[{name:"cold"},...fixture.edits];
const candidates=tracked?[["native",native]] as const:[["retained",retained],["native",native]] as const;
let lastInterface="";
for(const row of cases){
 if(row.contents)put(join(root,"lib/Greeter.cs"),row.contents);
 for(const unit of units){
  const name=unitTargetNameV1(unit.id),spec=join(area,"spec",name+".json");
  let canonical="";
  for(const [label,binary] of candidates){
   const store=join(area,row.name,label),result=await command(binary,["units","exec","--root",root,"--spec",spec,"--out-root",store],row.name+"-"+label+"-"+name);
   if(result.code!==0||result.error.includes("units.native-dotnet-exec.served")!==(label==="native"))throw Error(result.output+result.error);
   const out=readFileSync(join(store,name,"out.json"),"utf8"),face=readFileSync(join(store,name,"iface.json"),"utf8");
   if(canonical&&canonical!==out+face)throw Error(JSON.stringify({canonical,out,face}));
   canonical=out+face;
   const {interface:surface}=JSON.parse(face);
   if(label==="native"){
    if(lastInterface&&typeof row.stableInterface==="boolean"&&(surface===lastInterface)!==row.stableInterface)throw Error(face);
    lastInterface=surface;
   }
   console.log(JSON.stringify({label,case:row.name,unit:unit.id,milliseconds:result.milliseconds,output:JSON.parse(out).outputs,interface:surface}));
  }
 }
}
