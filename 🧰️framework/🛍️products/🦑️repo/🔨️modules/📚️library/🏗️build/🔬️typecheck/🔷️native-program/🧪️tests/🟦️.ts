import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {typecheckNativeClassV1,typecheckNativeCompilerV1,typecheckNativeConfigurationsV1,typecheckNativeLoadedV1,typecheckNativeNeedV1,typecheckNativeProgramV1,typecheckNativeUnionV1,verifyTypecheckNativeProgramV1} from "../🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import checked from "../../🔣️.json" with {type:"json"};
import {runTypecheckV1,typecheckArgumentsV1,typecheckCompileV1,typecheckConfigurationV1,typecheckProjectOfV1,typecheckDiagnosticsV1,type TypecheckCompileV1} from "../../🟦️.ts";
import vectors from "./🧫️fixtures/compiler-output.json" with {type:"json"};
import booking from "./🧫️fixtures/booking.json" with {type:"json"};
import {recordHostOutcomeV1,updateHostEstimateStoreV1,readHostEstimateStoreV1,emptyHostEstimateStoreV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../../🌡️host-capacity/🟦️.ts";

const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return realpathSync(directory);})();
const booked:number[]=[];
const hold=(async(options:{request:{fixedMegabytes:number}},body:(handle:object)=>Promise<unknown>)=>{booked.push(options.request.fixedMegabytes);return body({environment:{},reservedMegabytes:options.request.fixedMegabytes,inherited:false,bypassed:false,preempted:undefined});}) as never;
const fake={...policy,program:{...policy.program,package:relative(root,join(import.meta.dir,"🧫️fixtures")),executable:{default:"compiler-output.mjs"}}} as typeof policy;
const emitted=async(environment:Record<string,string>):ReturnType<TypecheckCompileV1>=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-output-")));
 try{
  writeFileSync(join(area,"tsconfig.json"),"{}");
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{},include:[],files:["a.ts"]}));
  return await typecheckNativeCompilerV1(fake)({root,script:"",configuration:join(area,"selected.json"),timeoutMs:60000,heapMegabytes:2048,environment:{...process.env,...environment},capacity:hold});
 }finally{rmSync(area,{recursive:true,force:true});}
};

test("the program run bounds its combined standard output and standard error",async()=>{
 const oracle=new Database(":memory:");
 try{
  const withinLimit=oracle.query<{accepted:number},[number,number,number]>("SELECT ?1 + ?2 <= ?3 AS accepted");
  for(const row of vectors.cases){
   expect(Boolean(withinLimit.get(row.stdout,row.stderr,policy.maximumOutputBytes)?.accepted)).toBe(row.accepted);
   const result=emitted({SEMIO_FIXTURE_STDOUT_BYTES:String(row.stdout),SEMIO_FIXTURE_STDERR_BYTES:String(row.stderr)});
   if(row.accepted)expect(Buffer.byteLength((await result).output)).toBe(row.stdout+row.stderr);
   else await expect(result).rejects.toMatchObject({cause:{key:"typecheck-native.compiler.output-limit"}});
  }
 }finally{oracle.close();}
},120000);

test("a chunk border inside a character damages no path: every error counts for its file",async()=>{
 const {files,errorsEach}=vectors.paths,outcome=await emitted({SEMIO_FIXTURE_PATHS:"1"});
 expect(Buffer.byteLength(outcome.output)).toBeGreaterThan(200000);
 expect(outcome.output).not.toContain("\uFFFD");
 const counts=new Map<string,number>();
 for(const row of typecheckDiagnosticsV1(outcome.output,root,new Set(files)))counts.set(row.file,(counts.get(row.file)??0)+1);
 expect([...counts].sort()).toEqual(files.map(file=>[file,errorsEach] as [string,number]).sort());
},120000);

test("the admitted program is the pinned one; a missing or other program is refused in both languages and nothing else starts",()=>{
 const program=typecheckNativeProgramV1(root),other=(change:Record<string,unknown>)=>({...policy,program:{...policy.program,...change}}) as typeof policy;
 verifyTypecheckNativeProgramV1(root,program);
 const refusal=(path:string,limits:typeof policy)=>{try{verifyTypecheckNativeProgramV1(root,path,limits,"darwin-arm64");}catch(error){return [(error as {cause:{key:string}}).cause.key,(error as Error).message.split(" / ").length];}return "admitted";};
 expect(refusal(program+"-absent",policy)).toEqual(["typecheck-native.compiler.missing",2]);
 expect(refusal(program,other({version:"7.0.3"}))).toEqual(["typecheck-native.compiler.version",2]);
 expect(refusal(program,other({distributions:[{host:"darwin-arm64",sha256:"0".repeat(64)}]}))).toEqual(["typecheck-native.compiler.hash",2]);
});

test("a run that outlives its budget ends with every process it started",async()=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-tree-"))),record=join(area,"grandchild");
 try{
  writeFileSync(join(area,"tsconfig.json"),"{}");
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{},include:[],files:["a.ts"]}));
  const outcome=await typecheckNativeCompilerV1(fake)({root,script:"",configuration:join(area,"selected.json"),timeoutMs:4000,heapMegabytes:2048,environment:{...process.env,SEMIO_FIXTURE_TREE:record},capacity:hold});
  expect(outcome.status).toBeNull();
  const pid=Number(readFileSync(record,"utf8"));
  expect(pid).toBeGreaterThan(1);
  await Bun.sleep(1000);
  expect(spawnSync("ps",["-o","stat=","-p",String(pid)],{encoding:"utf8"}).stdout.trim().replace(/^Z.*/u,"")).toBe("");
 }finally{rmSync(area,{recursive:true,force:true});}
},60000);

test("parts name each diagnostic once and keep its continuation lines",()=>{
 expect(typecheckNativeUnionV1(["a.ts(1,1): error TS2322: x\n  because\n","a.ts(1,1): error TS2322: x\n  because\nb.ts(2,1): error TS2307: y\n"])).toBe("a.ts(1,1): error TS2322: x\n  because\nb.ts(2,1): error TS2307: y");
});

const faults='import {nothing} from "./not-there.ts";\nexport const size:number="x";\nexport const need:{a:number;b:number}=((value:{a:number})=>value)({a:1});\nexport const loose=(value)=>value;\nexport const absent=({} as {a:number}).b;\nimport "./absent.css";\nexport const hashed:number=Bun.hash("x").toString()+process.cwd();\nexport const used=nothing;\n';
const bare='type Make=()=>(request:number)=>{alive():boolean}|undefined;\nexport const bare:Make=()=>()=>{};\nexport const declared:Make=()=>():void=>{};\n';

test("the same selection has the same verdict with 5.9.3 and 7.0.2, split or not; only the unannotated empty inner arrow differs",async()=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-verdict-")));
 try{
  mkdirSync(join(area,"lib"));
  writeFileSync(join(area,"tsconfig.json"),JSON.stringify({compilerOptions:{strict:true,noEmit:true,skipLibCheck:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler",allowImportingTsExtensions:true}}));
  writeFileSync(join(area,"lib/green.ts"),"export const fine:number=Number(process.env.A);\n");
  writeFileSync(join(area,"lib/red.ts"),faults);
  writeFileSync(join(area,"lib/bare.ts"),bare);
  const limits={...checked,projects:[{id:"mini",roots:["lib"],tsconfig:"tsconfig.json"}],scanRoots:["lib"],ambient:[],compiler:{...checked.compiler,script:relative(area,join(root,checked.compiler.script)),typeRoots:join(root,"node_modules/@types")}};
  const run=async(files:string[],compile:TypecheckCompileV1,name:string)=>{
   const result=await runTypecheckV1(area,{check:files,pairs:[]},typecheckArgumentsV1(files,limits),"en",{cacheDirectory:join(area,"cache-"+name),compile:request=>compile({...request,capacity:hold})},limits);
   return [result.status,result.diagnostics.map(row=>`${row.file}:${row.line}:${row.column} ${row.code}`).sort()];
  };
  const here={...policy,program:{...policy.program,package:join(relative(area,root),policy.program.package)}} as typeof policy,split=typecheckNativeCompilerV1({...here,maximumRoots:1}),native=typecheckNativeCompilerV1(here);
  for(const files of [["lib/green.ts"],["lib/green.ts","lib/red.ts"]]){
   const expected=await run(files,typecheckCompileV1,"script-"+files.length);
   expect(await run(files,native,"native-"+files.length)).toEqual(expected);
   expect(await run(files,split,"split-"+files.length)).toEqual(expected);
  }
  expect((await run(["lib/green.ts"],native,"green"))[0]).toBe("passed");
  expect(((await run(["lib/red.ts"],native,"red"))[1] as string[]).length).toBeGreaterThan(5);
  expect(await run(["lib/bare.ts"],typecheckCompileV1,"bare-script")).toEqual(["failed",["lib/bare.ts:2:28 TS2322","lib/bare.ts:3:32 TS2322"]]);
  expect(await run(["lib/bare.ts"],native,"bare-native")).toEqual(["failed",["lib/bare.ts:3:32 TS2322"]]);
 }finally{rmSync(area,{recursive:true,force:true});}
},600000);

test("a run books the first-run megabytes of its own class, far below the JavaScript compiler's, and configures no build information",async()=>{
 booked.length=0;
 await emitted({SEMIO_FIXTURE_STDOUT_BYTES:"1",SEMIO_FIXTURE_STDERR_BYTES:"0",SEMIO_HOST_CAPACITY_DIRECTORY:mkdtempSync(join(tmpdir(),"typecheck-native-booking-"))});
 expect(booked).toEqual([policy.capacity.firstRunMegabytes]);
 expect(policy.capacity.firstRunMegabytes).toBeLessThan(checked.compiler.capacity.firstRunMegabytes);
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-parts-")));
 try{
  writeFileSync(join(area,"tsconfig.json"),"{}");
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{tsBuildInfoFile:"x",incremental:true},include:[],files:["a","b","c"]}));
  const parts=typecheckNativeConfigurationsV1(join(area,"selected.json"),{...policy,maximumRoots:2}).map(part=>JSON.parse(part) as {files:string[];compilerOptions:Record<string,unknown>});
  expect(parts.map(part=>part.files)).toEqual([["a","b"],["c"]]);
  expect([parts[0]!.compilerOptions.incremental,parts[0]!.compilerOptions.tsBuildInfoFile,parts[0]!.compilerOptions.noUncheckedSideEffectImports]).toEqual([false,undefined,false]);
 }finally{rmSync(area,{recursive:true,force:true});}
},120000);

const oracle=(loaded:(number|null)[],capacity:object={},set=0)=>JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🔣️.json"),JSON.stringify({loaded,capacity,set})],{encoding:"utf8"}).stdout) as number[];
const library=policy.capacity.size.sets[0]!;
const unfloored={...policy,capacity:{...policy.capacity,...booking.unfloored}} as typeof policy;

test("a run books by the files it will load, never under a measured peak, and the first-run figure past the measured range",()=>{
 const loaded=booking.cases.map(row=>row.loaded);
 expect(loaded.map(count=>typecheckNativeNeedV1(count??undefined))).toEqual(booking.cases.map(row=>row.megabytes));
 expect(oracle(loaded)).toEqual(booking.cases.map(row=>row.megabytes));
 const every=Array.from({length:493},(_,index)=>269+index);
 expect(oracle(every,booking.unfloored)).toEqual(every.map(count=>typecheckNativeNeedV1(count,unfloored)));
 for(const [index,set] of policy.capacity.size.sets.entries()){
  for(const [count,peak] of set.points)expect(typecheckNativeNeedV1(count!,unfloored,set.points)).toBeGreaterThanOrEqual(peak!);
  for(const row of booking.sets.filter(row=>row.set===index)){
   const counts=row.cases.map(entry=>entry.loaded);
   expect([counts.map(count=>typecheckNativeNeedV1(count,policy,set.points)),oracle(counts,{},index)]).toEqual([row.cases.map(entry=>entry.megabytes),row.cases.map(entry=>entry.megabytes)]);
  }
 }
 expect(every.map(count=>typecheckNativeNeedV1(count,unfloored))).toEqual(every.map(count=>typecheckNativeNeedV1(count,unfloored)).sort((left,right)=>left-right));
});

const walked=(types:readonly string[]|undefined,limits:typeof policy=policy)=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-walk-")));
 try{
  mkdirSync(join(area,"lib"));
  for(const [file,text] of Object.entries(booking.walk))writeFileSync(join(area,file),text);
  writeFileSync(join(area,"tsconfig.json"),JSON.stringify({compilerOptions:types===undefined?{}:{types}}));
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{},include:[],files:[join(area,"lib/a.ts")]}));
  return typecheckNativeLoadedV1(join(area,"selected.json"),area,limits);
 }finally{rmSync(area,{recursive:true,force:true});}
};

test("the walk counts the imported files, type imports and JSON included, adds the measured base and gives up past the range or for other type packages",()=>{
 expect(walked(booking.types)).toBe(booking.walked+library.baseFiles);
 expect(walked(undefined)).toBeUndefined();
 expect(walked(["bun"])).toBeUndefined();
 expect(walked(booking.types,{...policy,capacity:{...policy.capacity,size:{...policy.capacity.size,sets:[{...library,points:[[library.baseFiles+2,1]]}]}}} as typeof policy)).toBeUndefined();
});

const ending=async(ends:number,types:readonly string[]=booking.types,directory:string=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-store-"))))=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-ended-")));
 booked.length=0;
 try{
  writeFileSync(join(area,"tsconfig.json"),JSON.stringify({compilerOptions:{types}}));
  writeFileSync(join(area,"a.ts"),"export const a=1;\n");
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{},include:[],files:[join(area,"a.ts")]}));
  return await typecheckNativeCompilerV1(fake)({root,script:"",configuration:join(area,"selected.json"),timeoutMs:60000,heapMegabytes:2048,environment:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory,SEMIO_FIXTURE_ENDED:join(area,"ends"),SEMIO_FIXTURE_ENDS:String(ends)},capacity:hold});
 }finally{rmSync(area,{recursive:true,force:true});}
};

test("a run ended for memory is repeated once with a larger booking and teaches the next one; twice ended is a refusal, never a type error",async()=>{
 const store=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-learned-")));
 try{
  const small=await ending(0,booking.types,store);
  expect([booked,small.output.trim()]).toEqual([[policy.capacity.minimumMegabytes],`ceiling ${policy.capacity.minimumMegabytes-policy.capacity.parentMegabytes}MiB`]);
  const repeated=await ending(1,booking.types,store);
  expect([repeated.status,booked]).toEqual([0,[policy.capacity.minimumMegabytes,policy.capacity.firstRunMegabytes]]);
  await ending(0,booking.types,store);
  expect(booked[0]!).toBeGreaterThan(policy.capacity.minimumMegabytes);
  await expect(ending(2)).rejects.toMatchObject({cause:{key:"typecheck-native.capacity.ended"}});
  expect(booked.length).toBe(2);
 }finally{rmSync(store,{recursive:true,force:true});}
},120000);

const within=async(outer:number|undefined,ends=0)=>{
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-within-"))),lines:string[]=[],asked:number[]=[];
 const gate=(async(options:{request:{fixedMegabytes:number}},body:(handle:object)=>Promise<unknown>)=>{asked.push(options.request.fixedMegabytes);return body({environment:{},reservedMegabytes:outer??options.request.fixedMegabytes,inherited:outer!==undefined,bypassed:false,preempted:undefined});}) as never;
 try{
  writeFileSync(join(area,"tsconfig.json"),JSON.stringify({compilerOptions:{types:booking.types}}));
  writeFileSync(join(area,"a.ts"),"export const a=1;\n");
  writeFileSync(join(area,"selected.json"),JSON.stringify({extends:join(area,"tsconfig.json"),compilerOptions:{},include:[],files:[join(area,"a.ts")]}));
  const outcome=await typecheckNativeCompilerV1(fake,line=>lines.push(line))({root,script:"",configuration:join(area,"selected.json"),timeoutMs:60000,heapMegabytes:2048,environment:{...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:join(area,"store"),SEMIO_FIXTURE_ENDED:join(area,"ends"),SEMIO_FIXTURE_ENDS:String(ends)},capacity:gate}).then(value=>({value}),(error:unknown)=>({error:(error as {cause?:{key:string;values:Record<string,number>}}).cause}));
  return {...outcome,lines,asked} as {value?:{status:number|null;output:string};error?:{key:string;values:Record<string,number>};lines:string[];asked:number[]};
 }finally{rmSync(area,{recursive:true,force:true});}
};
const least=policy.capacity.minimumMegabytes,beside=policy.capacity.parentMegabytes;

test("inside an outer booking that is large enough, and without one, a run starts at once, books nothing more and says nothing",async()=>{
 const large=await within(4096),alone=await within(undefined);
 for(const run of [large,alone])expect([run.value?.status,run.lines,run.asked]).toEqual([0,[],[least]]);
 expect(alone.value?.output.trim()).toBe(`ceiling ${least-beside}MiB`);
});

test("inside a smaller outer booking a run says both figures in English and German and runs within it",async()=>{
 const run=await within(300);
 expect([run.value?.status,run.asked,run.value?.output.trim()]).toEqual([0,[least],`ceiling ${300-beside}MiB`]);
 expect(run.lines).toEqual([`The type check expects ${least} MB, the outer booking holds 300 MB; it runs within that booking / Die Typprüfung erwartet ${least} MB, die äußere Buchung hält 300 MB; sie läuft innerhalb dieser Buchung`]);
});

test("ended for memory inside a smaller outer booking, the error names both figures and the run is not repeated",async()=>{
 const run=await within(300,1);
 expect([run.error?.key,run.error?.values,run.asked]).toEqual(["typecheck-native.capacity.ended-within",{expected:least,held:300},[least]]);
});

test("a small file of the library, of the root configuration and of a server project books small, through the configuration the command writes",()=>{
 const rows=["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🟦️.ts","🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧪️tests/current-byte-files/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/🖥️server/🎛️coordinator/🎫️ticket/🟦️.ts"];
 const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-projects-")));
 try{
  expect(rows.map(file=>typecheckProjectOfV1(file).id)).toEqual(["library","workspace","server-next"]);
  for(const file of rows){
   const project=typecheckProjectOfV1(file),path=join(area,project.id+".tsconfig.json");
   writeFileSync(path,typecheckConfigurationV1(root,project,[file],area));
   const loaded=typecheckNativeLoadedV1(path,root);
   expect(loaded,`The type packages or the size of ${file} are outside the measured table of ${project.tsconfig}: measure them again and update capacity.size of the native program / Die Typpakete oder die Größe von ${file} liegen außerhalb der gemessenen Tabelle von ${project.tsconfig}: neu messen und capacity.size des nativen Programms nachführen`).toBeDefined();
   expect(loaded!).toBeGreaterThan(0);
  }
 }finally{rmSync(area,{recursive:true,force:true});}
},120000);

const outcome=(peakMegabytes:number,endedAtMs=Date.now())=>({operation:"exec",jobs:1,peakMegabytes,defaultMegabytes:policy.capacity.firstRunMegabytes,activeMilliseconds:1,peakAtMilliseconds:1,endedAtMs,keepPeak:true});
const taught=async(directory:string,name:string,peak:number)=>updateHostEstimateStoreV1(directory,BUILD_HOST_CAPACITY_POLICY_V1,held=>recordHostOutcomeV1(BUILD_HOST_CAPACITY_POLICY_V1,held,[name],outcome(peak)),{now:Date.now});

test("the class of a run names its set and its step, as the table and the Python reader say",()=>{
 const sets=policy.capacity.size.sets,rows=booking.classes.cases;
 expect(rows.map(row=>typecheckNativeClassV1(row.loaded??undefined,sets[row.set]))).toEqual(rows.map(row=>row.class));
 for(const [index] of sets.entries()){
  const own=rows.filter(row=>row.set===index);
  expect(JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../🔣️.json"),JSON.stringify({loaded:own.map(row=>row.loaded),set:index,classes:true})],{encoding:"utf8"}).stdout)).toEqual(own.map(row=>row.class));
 }
 expect(typecheckNativeClassV1(300,undefined)).toBe(policy.capacity.classes.beyond);
 expect(sets.reduce((sum,set)=>sum+set.points.length,1)).toBeLessThan(BUILD_HOST_CAPACITY_POLICY_V1.estimates.maximumClasses/8);
});

test("a high peak raises the runs of its own set and step only; the class every size once shared is read by none",async()=>{
 const store=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-native-steps-")));
 const run=async(types:readonly string[]=booking.types)=>{await ending(0,types,store);return booked[0]!;};
 const least=policy.capacity.minimumMegabytes,next=policy.capacity.size.sets[1]!.types as readonly string[];
 try{
  for(const name of [booking.classes.old,"typecheck-loaded-ranged:library:438","typecheck-loaded-ranged:root:269"])await taught(store,name,2000);
  expect([await run(),await run(next)]).toEqual([least,least]);
  await taught(store,"typecheck-loaded-ranged:library:269",2000);
  expect([await run(),await run(next)]).toEqual([2500,least]);
  await taught(store,"typecheck-loaded-ranged:server-next:273",1000);
  expect(await run(next)).toBe(1250);
  expect(Object.keys(readHostEstimateStoreV1(store).classes)).toContain(booking.classes.old);
 }finally{rmSync(store,{recursive:true,force:true});}
},120000);

test("the store keeps a bounded number of classes, so a name nothing writes any more falls out",()=>{
 const limit=BUILD_HOST_CAPACITY_POLICY_V1.estimates.maximumClasses;
 let held=recordHostOutcomeV1(BUILD_HOST_CAPACITY_POLICY_V1,emptyHostEstimateStoreV1(),[booking.classes.old],outcome(654,1));
 for(let index=0;index<limit;index++)held=recordHostOutcomeV1(BUILD_HOST_CAPACITY_POLICY_V1,held,[`other:${index}`],outcome(1,index+2));
 expect(Object.keys(held.classes).length).toBe(limit);expect(held.classes[booking.classes.old]).toBeUndefined();
});
