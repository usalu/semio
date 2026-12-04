import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),[binary,area]=process.argv.slice(2);
if(!binary||!area)throw Error("Native Rust oracle binary and owned artifact directory required");
const domain="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const tracked=process.env.SEMIO_GO_TRACKED_GRAPH,frontend=process.env.SEMIO_GO_PUBLIC_REPO;
const source=tracked?join(root,domain,"../../../🧾️yaml/📦️packages/🐹️go"):join(area,"s"),loader=(name:string)=>import(pathToFileURL(join(root,domain,name)).href);
const {planGoUnitsV1}=await loader("🐹️go/🟦️.ts");
const {planUnitsV1,readUnitGraphV1,readUnitsPolicyV1}=await loader("🕸️graph/🟦️.ts");
const {unitSpecsV1,unitTargetNameV1}=await loader("🏗️emit/🟦️.ts");
const {runUnitsCommandV1}=await loader("⌨️command/🟦️.ts");
const fixture=JSON.parse(readFileSync(join(domain,"🐹️go/🏃️execution/🧪️tests/🔣️.json"),"utf8"));
if(process.env.SEMIO_GO_TEST_STD==="1") fixture.files["use/use.go"]=
 'package use\nimport ("example.test/admitted/model";"math/bits")\nfunc Read() int { return bits.OnesCount(uint(model.Value())) }\n';
mkdirSync(join(area,"c"),{recursive:true});
process.env.GOCACHE=join(area,"c");
const policy=readUnitsPolicyV1(JSON.parse(readFileSync(join(root,domain,"🔣️.json"),"utf8")));
const inventory=Bun.spawnSync(["repo","tools","list","--json"],{stdout:"pipe",stderr:"pipe"});
if(inventory.exitCode!==0)throw Error(inventory.stderr.toString());
const compiler=JSON.parse(inventory.stdout.toString()).find((row:any)=>row.id==="go").command;
const run=(argv:string[],cwd=root,overrides:Record<string,string>={})=>Bun.spawnSync([compiler,...argv],{
 cwd,env:{...process.env,GOENV:"off",GOTOOLCHAIN:"local",GOWORK:"off",...overrides},stdout:"pipe",stderr:"pipe",timeout:30000,
});
const version=run(["version"]).stdout.toString().trim();
const [goos,goarch]=version.split(" ").at(-1)!.split("/");
const goMinor=Number(version.split(" ")[2]!.split(".")[1]);
const write=(name:string,bytes:string|Uint8Array)=>{mkdirSync(dirname(name),{recursive:true});writeFileSync(name,bytes);};
const ports={write:()=>{},progress:async()=>{},check:()=>{},signal:new AbortController().signal,language:(lang?:string)=>lang??"en",
 files:async()=>{throw Error("Go exec does not inventory Git");},run:async(argv:string[], options:{cwd:string;env:Record<string,string>})=>{
 const result=run(argv.slice(1),options.cwd,options.env);
 return {code:result.exitCode,output:result.stdout.toString()+result.stderr.toString()};
}};
if(!tracked)for(const [name,text] of Object.entries(fixture.files))write(join(source,name),text as string);
const graph=tracked?readUnitGraphV1(JSON.parse(readFileSync(tracked,"utf8")),policy)
 :readUnitGraphV1(planGoUnitsV1({files:Object.keys(fixture.files),read:(name:string)=>readFileSync(join(source,name),"utf8")},
 {policy,context:{goos,goarch,goMinor,cgo:false,tags:[]},toolchain:version,tests:false}).graph);
const specs=join(area,"sp");
for(const [name,text] of Object.entries(unitSpecsV1(planUnitsV1(graph),specs)))write(name,text as string);
for(const {id} of graph.units.slice(Number(process.env.SEMIO_GO_TEST_FROM??0))){
 const name=unitTargetNameV1(id),common=["--root",source,"--spec",join(specs,name+".json")];
 const native=join(area,"n"),retained=join(area,"r");
 const began=performance.now();
 const result=frontend?await (async()=>{
  const process=Bun.spawn([frontend,"units","exec",...common,"--out-root",native],{stdout:"pipe",stderr:"pipe",
   env:{...Bun.env,SEMIO_REPO_PROFILE:"1",SEMIO_LANGUAGE:"en"}});
  const [exitCode,stdout,stderr]=await Promise.all([process.exited,new Response(process.stdout).text(),new Response(process.stderr).text()]);
  if(!stderr.includes("units.native-go-exec.served"))throw Error(stderr);
  console.error(stderr);
  return {exitCode,stdout,stderr};
 })():Bun.spawnSync([binary,tracked?root:area,compiler,...common,"--out-root",native],{stdout:"pipe",stderr:"pipe"});
 if(result.exitCode!==0)throw Error(result.stderr.toString()+"\n"+result.stdout.toString());
 const elapsed=Math.round(performance.now()-began);
 await runUnitsCommandV1(root,["exec",...common,"--out-root",retained],ports);
 for(const file of ["out.json","iface.json"]){
  const one=readFileSync(join(native,name,file),"utf8"),two=readFileSync(join(retained,name,file),"utf8");
  if(one!==two){console.error(JSON.stringify({id,file,one,two}));throw Error("Receipt parity mismatch");}
 }
 const iface=JSON.parse(readFileSync(join(native,name,"iface.json"),"utf8")),archive=join(area,name+".x");
 write(archive,Buffer.from(JSON.parse(iface.artifact).files[id.slice(3)],"base64"));
 const listed=run(["tool","pack","t",archive]);
 if(listed.exitCode!==0||JSON.stringify(listed.stdout.toString().trim().split(/\s+/))!==JSON.stringify(fixture.archiveMembers))
  throw Error(listed.stderr.toString()+"\n"+listed.stdout.toString());
 console.log(JSON.stringify({id,elapsed,version,receiptBytes:"equal",members:listed.stdout.toString().trim()}));
}
if(!tracked&&!frontend&&process.env.SEMIO_GO_TEST_STD!=="1"){
 const id=fixture.units[1]!,name=unitTargetNameV1(id),out=join(area,"n"),face=join(out,name,"iface.json");
 const prior=readFileSync(face,"utf8");
 write(join(source,"use/use.go"),fixture.invalidConsumer);
 const common=["--root",source,"--spec",join(specs,name+".json")];
 const result=Bun.spawnSync([binary,area,compiler,...common,"--out-root",out],{stdout:"pipe",stderr:"pipe"});
 if(result.exitCode===0||!result.stdout.toString().includes(fixture.diagnostic)||readFileSync(face,"utf8")!==prior)
  throw Error(result.stdout.toString()+"\n"+result.stderr.toString());
 let failed=false;
 try{await runUnitsCommandV1(root,["exec",...common,"--out-root",join(area,"r")],ports);}catch{failed=true;}
 if(!failed||readFileSync(join(out,name,"out.json"),"utf8")!==readFileSync(join(area,"r",name,"out.json"),"utf8"))
  throw Error("Failed dependency receipt differs.");
 console.log(JSON.stringify({id,failed:true,diagnostic:fixture.diagnostic,priorInterfacePreserved:true,receiptBytes:"equal"}));
}
