/** 🔬️ Simulated 600 s baseline timeouts on the land gates of an overlay: `bun simulate.ts <overlay>`; prints one JSON line per scenario (gate status, reason, retry-later, live calls, first lines). */
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
const overlay=process.argv[2]!,land=join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const imp=(path:string)=>import(join(land,path));
const [{default:policy},{landArgumentsV1,landCheckoutV1},{landRetryLaterV1},{landRunV1},{landBaselineV1,landBaselineLedgerPathV1},{landTypecheckBaselineV1},{renderTypecheckResultV1}]=await Promise.all([
 import(join(land,"🔣️.json"),{with:{type:"json"}}),imp("🟦️.ts"),imp("⌨️command/🟦️.ts"),imp("🧭️flow/🟦️.ts"),imp("📒️baseline/🟦️.ts"),imp("📒️baseline/🔬️typecheck/🟦️.ts"),import(join(land,"../🔬️typecheck/🟦️.ts"))]);
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const A0="export const a:number=1;\nexport function f(){\n return 1;\n}\n",B0="import {a} from \"./a.ts\";\nexport const b=a;\n",TEST="lib/🧪️tests/🟦️.ts",NOW=1_800_000_000_000,inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(join(overlay,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]}};
 write(root,"lib/a.ts",A0);write(root,"lib/b.ts",B0);write(root,TEST,"test one\n");
 return {root,limits,cache,stage};
};
const stub={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string)=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language:"en",environment:{}});
const timeout=()=>Object.assign(Error("compiler.timeout: no result within 600 s"),{code:"timeout"});
const render=(rows:{file:string;code:string;message:string}[])=>renderTypecheckResultV1({version:1,status:rows.length?"failed":"passed",seconds:1,files:2,importers:1,truncated:false,errors:rows.length,elsewhere:0,drift:[],diagnostics:rows.map(row=>({line:3,column:1,checked:true,...row}))},"en").split("\n");
const RED={file:"lib/b.ts",code:"TS2741",message:"Property 'finalLinks' is missing."};
const scratch=async(run:(directory:string)=>Promise<unknown>)=>{const directory=mkdtempSync(join(tmpdir(),"semio-tg2-sim-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;try{return await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}};
const show=(name:string,result:any,calls:string[])=>{const gate=result.gates.find((row:any)=>row.id===(name.startsWith("tests")?"tests":"typecheck"));console.log(JSON.stringify({scenario:name,gate:gate.status,verdict:gate.verdict??null,cause:gate.cause??null,refusal:result.refusal??null,retryLater:landRetryLaterV1(result),liveCalls:calls.length,detail:gate.detail.map((line:string)=>line.slice(0,330))}));};
const typecheck=(name:string,attempts:("timeout"|"red"|"green")[])=>scratch(async directory=>{
 const env=mini(directory),calls:string[]=[];
 landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts",A0.replace("return 1","return 2"));
 const run=async(input:any)=>{const answer=attempts[Math.min(calls.length,attempts.length-1)]!;calls.push(input.files.join(","));if(answer==="timeout")throw timeout();return answer==="red"?{passed:false,lines:render([RED])}:{passed:true,lines:render([])};};
 const typecheckBaseline=landTypecheckBaselineV1({root:env.root,run,now:()=>NOW});
 show(name,await landRunV1(env.root,request(env.stage),{...stub,typecheck:async()=>({passed:false,lines:render([RED])}),typecheckBaseline,cacheDirectory:env.cache,now:inSlot},env.limits),calls);
});
const tests=(name:string,attempts:("timeout"|"red")[])=>scratch(async directory=>{
 const env=mini(directory),calls:string[]=[];
 landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");
 const run=async(input:any)=>{
  if(!input.files.includes(TEST))return {passed:true,lines:[]};
  if(input.overlay===env.root){const answer=attempts[Math.min(calls.length,attempts.length-1)]!;calls.push("live");if(answer==="timeout")throw timeout();return {passed:false,lines:[TEST+": failed"],failures:[{file:TEST,names:["same"],detail:"d"}]};}
  return {passed:false,lines:[TEST+": failed"],failures:[{file:TEST,names:["same"],detail:"d"}]};
 };
 const baseline=landBaselineV1({root:env.root,tests:run,now:()=>NOW});
 show(name,await landRunV1(env.root,request(env.stage),{...stub,tests:run,baseline,cacheDirectory:env.cache,now:inSlot},env.limits),calls);
});
await typecheck("typecheck: live baseline times out twice",["timeout"]);
await typecheck("typecheck: live baseline times out once, then reports the live red",["timeout","red"]);
await typecheck("typecheck: live baseline times out once, then is green (stage caused it)",["timeout","green"]);
await tests("tests: live baseline times out twice",["timeout"]);
await tests("tests: live baseline times out once, then reports the same red",["timeout","red"]);
