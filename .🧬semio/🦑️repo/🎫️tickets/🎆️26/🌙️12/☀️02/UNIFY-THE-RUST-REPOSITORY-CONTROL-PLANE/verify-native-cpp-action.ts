import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";

const checkout=process.cwd(),[binary,area,expected="retained"]=process.argv.slice(2);
if(!binary||!area)throw Error("Expected a repository executable and an owned artifact directory");
const timeout=Number(process.env.SEMIO_TEST_CPP_TIMEOUT_MS??"40000");
if(!Number.isInteger(timeout)||timeout<1||timeout>360000)throw Error("Invalid fixture timeout");
const domain="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const from=(name:string)=>import(pathToFileURL(join(checkout,domain,name)).href);
const fixture=JSON.parse(readFileSync(join(checkout,domain,"⌨️command/🚏️plan/🧪️tests/🛠️cpp.json"),"utf8"));
const {planCppUnitsV1}=await from("🛠️cpp/🟦️.ts");
const {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1,unitsSchemaFailuresV1}=await from("🕸️graph/🟦️.ts");
const {unitSpecsV1,unitTargetNameV1}=await from("🏗️emit/🟦️.ts");
const environment={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_TOOL_REPO:binary,SEMIO_SOURCE_SNAPSHOT_MODE:"off"};
const root=join(area,"src"),spec=join(area,"spec"),output=join(area,"out");
function put(path:string,text:string){mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);}
const hash=(value:string)=>new Bun.CryptoHasher("sha256").update(value).digest("hex");
const probe=Bun.spawnSync([binary,"tools","exec","--light","cc","--","--version"],{cwd:checkout,env:environment,stdout:"pipe",stderr:"pipe"});
if(probe.exitCode!==0)throw Error(probe.stderr.toString());
const toolchain=probe.stdout.toString().split("\n")[0]!;
for(const [name,text] of Object.entries(fixture.files))put(join(root,name),String(text));
const model={compiler:{c:"cc",cxx:"c++",version:toolchain},targets:[
 {name:"core",type:"static",sourceDirectory:".",sources:["src/core.cpp"],includeDirectories:["include"],publicIncludeDirectories:["include"],flags:[],defines:[],dependencies:[]},
 {name:"front",type:"executable",sourceDirectory:".",sources:["src/front.cpp"],includeDirectories:["include"],publicIncludeDirectories:[],flags:[],defines:[],dependencies:["core"]},
]};
const policy=readUnitsPolicyV1(JSON.parse(readFileSync(join(checkout,domain,"🔣️.json"),"utf8")));
const graph=readUnitGraphV1(planCppUnitsV1(model,{files:Object.keys(fixture.files),read:(name:string)=>readFileSync(join(root,name),"utf8")},{policy}),policy);
for(const [filename,contents] of Object.entries(unitSpecsV1(planUnitsV1(graph),spec)))put(filename,String(contents));
for(const unit of fixture.units as string[]){
 const name=unitTargetNameV1(unit),started=performance.now();
 const result=Bun.spawnSync([binary,"units","exec","--root",root,"--spec",join(spec,name+".json"),"--out-root",output],{
  cwd:checkout,env:environment,stdout:"pipe",stderr:"pipe",timeout,
 });
 const stderr=result.stderr.toString(),stdout=result.stdout.toString(),elapsedMs=Math.round(performance.now()-started);
 put(join(area,name+".log"),stderr+"\n"+stdout);
 if(result.exitCode!==0){console.log(JSON.stringify({expected,unit,elapsedMs,status:result.exitCode,stderr:stderr.slice(-1800)}));process.exitCode=1;break;}
 if((expected==="native")!==stderr.includes("units.native-cpp-exec.served"))throw Error(stderr);
 const receipt=JSON.parse(readFileSync(join(output,name,"out.json"),"utf8"));
 if(!receipt.ok||unitsSchemaFailuresV1("OutFile",receipt).length)throw Error(JSON.stringify(receipt));
 const edges=unit==="cpp:front"?[["cpp:core",JSON.parse(readFileSync(join(output,unitTargetNameV1("cpp:core"),"out.json"),"utf8")).closure]]:[];
 if(receipt.closure!==hash(JSON.stringify({d:edges,o:receipt.outputs})))throw Error("Unsettled implementation closure: "+unit);
 if(unit==="cpp:core"){
  const iface=JSON.parse(readFileSync(join(output,name,"iface.json"),"utf8"));
  if(iface.kind!=="cpp-public-headers"||unitsSchemaFailuresV1("InterfaceFile",iface).length)throw Error(JSON.stringify(iface));
 }
 console.log(JSON.stringify({expected,unit,elapsedMs,toolchain,key:receipt.key,closure:receipt.closure,outputs:receipt.outputs}));
}
