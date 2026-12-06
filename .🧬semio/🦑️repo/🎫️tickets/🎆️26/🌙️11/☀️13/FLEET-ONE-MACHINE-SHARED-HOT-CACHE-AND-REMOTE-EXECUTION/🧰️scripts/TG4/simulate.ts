import {mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
const OV="/Users/ueli/.l-H403/o/3f08/TG4",L=`${OV}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land`;
const policy=(await import(`${L}/🔣️.json`,{with:{type:"json"}})).default,{landArgumentsV1,landCheckoutV1}=await import(`${L}/🟦️.ts`),{landRunV1}=await import(`${L}/🧭️flow/🟦️.ts`),{landBaselineV1}=await import(`${L}/📒️baseline/🟦️.ts`);
const TEST="lib/🧪️tests/🟦️.ts",NOW=1_800_000_000_000,inSlot=()=>new Date(2026,10,27,12,3,0).getTime(),pick=(s:string,i:number)=>i<s.length?s[i]!:"-";
const write=(d:string,f:string,t:string)=>{mkdirSync(dirname(join(d,f)),{recursive:true});writeFileSync(join(d,f),t);};
const stub={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const one=async(stage:string,live:string)=>{
 delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 const directory=mkdtempSync(join(tmpdir(),"semio-tg4-sim-")),root=join(directory,"live"),cache=join(directory,"cache"),sd=join(directory,"stage");
 try{
  mkdirSync(join(root,"locks"),{recursive:true});write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));write(root,"package.json","{}");write(root,"landings.md","# landings\n");symlinkSync(`${OV}/node_modules`,join(root,"node_modules"),"junction");
  const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]}} as any;
  write(root,"lib/a.ts","export const a=1;\n");write(root,TEST,"test one\n");
  landCheckoutV1(root,sd,["lib/a.ts"],{lane:"T1",title:"Test landing"},root,limits);write(join(sd,"tree"),"lib/a.ts","export const a=2;\n");
  const calls={overlay:0,live:0};
  const tests=async(request:any)=>{if(!request.files.includes(TEST))return {passed:true,lines:[]};const onLive=request.overlay===root,a=onLive?pick(live,calls.live++):pick(stage,calls.overlay++);return a==="R"?{passed:false,lines:[TEST+": failed"],failures:[{file:TEST,names:["t"],detail:"d"}]}:{passed:true,lines:[]};};
  const result:any=await landRunV1(root,{mode:"check",directory:sd,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language:"en",environment:{}},{...stub,tests,baseline:landBaselineV1({root,tests,now:()=>NOW}),cacheDirectory:cache,now:inSlot} as any,limits);
  const gate=result.gates.find((row:any)=>row.id==="tests");
  return `stage ${stage} / live ${live}: status ${result.status}, gate ${gate.status}, verdict ${gate.verdict}, cause ${gate.cause??"-"}, refusal ${result.refusal??"-"}, runs stage ${calls.overlay} live ${calls.live}`;
 }finally{rmSync(directory,{recursive:true,force:true});}
};
for(const [s,l] of [["RRR","GGG"],["RRG","GRG"],["RGG","GGG"],["RGG","GRG"]] as const)console.log(await one(s,l));
