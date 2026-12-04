import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, realpathSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const [worker,program,area]=process.argv.slice(2);
if(!worker||!program||!area)throw Error("Expected the native action worker, resolved compiler and proof directory");
const repository=process.cwd(), compiler=realpathSync(program);
if(compiler!==program)throw Error("Physical installed compiler required");
const manifest=JSON.parse(readFileSync("🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🔣️.json","utf8"));
const distribution=manifest.platforms.find((row:{platform:string;architecture:string})=>row.platform===process.platform&&row.architecture===process.arch);
const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const receipt=JSON.parse(readFileSync(join(dirname(compiler),".toolchain.json"),"utf8"));
if(!distribution||receipt.version!==manifest.version||receipt.target!==distribution.target||receipt.archiveSha256!==distribution.sha256||
 receipt.binarySha256!==digest(readFileSync(compiler)))throw Error("Installed Print compiler does not match the pinned physical receipt");
const domain=join(repository,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units");
const {planTexUnitsV1,texUnitExecutorV1}=await import(join(domain,"📓️tex/🟦️.ts"));
const {planUnitsV1,readUnitsPolicyV1}=await import(join(domain,"🕸️graph/🟦️.ts"));
const {fileUnitsStoreV1,runUnitsV1}=await import(join(domain,"🏃️engine/🟦️.ts"));
const {unitTargetNameV1}=await import(join(domain,"🏗️emit/🟦️.ts"));
const fixture=JSON.parse(readFileSync(join(domain,"📓️tex/🏃️execution/🧪️tests/🔣️.json"),"utf8"));
const policy=readUnitsPolicyV1(JSON.parse(readFileSync(join(domain,"🔣️.json"),"utf8")));
const root=join(area,"source"), specs=join(area,"spec");
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
for(const [name,text] of Object.entries(fixture.files))put(join(root,name),String(text));
put(join(root,"notes/base.aux"),"workspace sentinel");
const env={...process.env,TMPDIR:join(area,"tmp"),TECTONIC_CACHE_DIR:process.env.TECTONIC_CACHE_DIR??join(area,"cache")};
mkdirSync(env.TMPDIR,{recursive:true});
mkdirSync(env.TECTONIC_CACHE_DIR,{recursive:true});
const graph=planTexUnitsV1({files:Object.keys(fixture.files),read:(name:string)=>fixture.files[name]},{
 policy,toolchain:"Tectonic "+manifest.version});
const plan=planUnitsV1(graph);
if(JSON.stringify(plan.order)!==JSON.stringify(fixture.documents))throw Error("Unexpected TeX fixture plan");

async function capture(argv:string[],cwd:string,name:string,extra:Record<string,string>={}){
 const begin=performance.now();
 const child=Bun.spawn(argv,{cwd,env:{...env,...extra},stdout:"pipe",stderr:"pipe",timeout:180_000});
 const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 put(join(area,name+".log"),stdout+stderr);
 return {code,output:stdout+stderr,milliseconds:Math.round(performance.now()-begin)};
}

const native=join(area,"native");
const checked=new Map<string,{out:any;face:any}>();
for(const id of plan.order){
 const name=unitTargetNameV1(id), path=join(specs,name+".json");
 put(path,JSON.stringify(plan.byId.get(id)));
 const result=await capture([worker,repository,compiler,"units","exec","--spec",path,"--root",root,"--out-root",native],repository,"native-"+name);
 if(result.code!==0)throw Error(result.output);
 const out=JSON.parse(readFileSync(join(native,name,"out.json"),"utf8")),face=JSON.parse(readFileSync(join(native,name,"iface.json"),"utf8"));
 if(!out.ok||id===fixture.documents[0]&&!face.artifact.includes("\\newlabel{base}"))throw Error(JSON.stringify({out,face}));
 checked.set(id,{out,face});
 console.log(JSON.stringify({engine:"native",id,milliseconds:result.milliseconds,output:out.outputs,interface:face.interface}));
}
let calls=0;
const compile=texUnitExecutorV1({workspace:root, outputRoot: join(area,"retained-stage"),run:async (argv:string[],options:{cwd:string;env:Record<string,string>})=>{
 if(argv[0]!=="tectonic")throw Error("Unexpected compiler");
 calls++;
 return capture([compiler,...argv.slice(1)],options.cwd,"retained-"+calls,options.env);
}});
const store=fileUnitsStoreV1(join(area,"retained")),controller=new AbortController();
const run=()=>runUnitsV1(plan,policy,{digest:(name:string)=>digest(readFileSync(join(root,name))),execute:compile},store,{concurrency:1,signal:controller.signal});
const cold=await run(),warm=await run();
if(cold.ran!==2||warm.hit!==2||calls!==2)throw Error(JSON.stringify({cold,warm,calls}));
for(const row of cold.units){
 const native=checked.get(row.id)!,retained=store.receipt(row.key);
 if(!retained?.ok||row.key!==native.out.key||retained.outputs!==native.out.outputs||retained.interface!==native.face.interface||retained.artifact!==native.face.artifact
    ||store.latest(row.id)?.interfaceClosure!==native.face.closure||digest(JSON.stringify({d:[],o:retained.outputs}))!==native.out.closure)
  throw Error(JSON.stringify({native,retained}));
}
if(readFileSync(join(root,"notes/base.aux"),"utf8")!=="workspace sentinel")throw Error("Action changed the original auxiliary");
console.log(JSON.stringify({engine:"retained",cold:cold.ran,warm:warm.hit,calls,canonicalReceipts:checked.size,compiler:receipt.version,sha256:receipt.binarySha256}));
