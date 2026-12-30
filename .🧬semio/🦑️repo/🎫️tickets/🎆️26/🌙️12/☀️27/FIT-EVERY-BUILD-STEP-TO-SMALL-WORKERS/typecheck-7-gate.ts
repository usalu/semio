/** 🚉️ `landTypecheckV1` of stage A over tiny checkouts of its own, green and red, then the baseline split over a line only 7.0.2 reports (the shape of `green-heal/🔌️real`), with and without a new error beside it: which program runs and how it ends. Usage: bun typecheck-7-gate.ts <mirror of stage A> (run from the repository root, under an outer grant). */
import {mkdirSync,mkdtempSync,realpathSync,rmSync,symlinkSync,writeFileSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const root=process.cwd(),mirror=process.argv[2]!,library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const gates=await import(join(mirror,library,"🏗️build/🚉️land/🔬️gates/🟦️.ts"));
const area=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-7-gate-")));
let failed=false;
try{
 mkdirSync(join(area,"lib"));
 symlinkSync(join(root,"node_modules"),join(area,"node_modules"));
 writeFileSync(join(area,"tsconfig.json"),JSON.stringify({compilerOptions:{strict:true,noEmit:true,skipLibCheck:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler"}}));
 writeFileSync(join(area,"lib/green.ts"),"export const fine:number=Number(process.env.A);\n");
 writeFileSync(join(area,"lib/red.ts"),'export const size:number="x";\n');
 for(const [file,expected] of [["lib/green.ts",true],["lib/red.ts",false]] as const){
  const outcome=await gates.landTypecheckV1(area,[file],"en");
  console.log("GATE",file,"passed",outcome.passed,"expected",expected,"\n"+outcome.lines.join("\n"));
  failed||=outcome.passed!==expected;
 }
}finally{rmSync(area,{recursive:true,force:true});}
const baseline=await import(join(mirror,library,"🏗️build/🚉️land/📒️baseline/🔬️typecheck/🟦️.ts"));
const known='type Flight={version:1;n:number};\ntype Port={read():Flight|undefined};\nexport function flight(found:unknown):Port{\n return Object.freeze({read(){return found?{version:1,n:1}:undefined;}});\n}\n';
const checkout=(name:string):string=>{
 const folder=realpathSync(mkdtempSync(join(tmpdir(),"typecheck-7-"+name+"-")));
 mkdirSync(join(folder,"lib"));
 symlinkSync(join(root,"node_modules"),join(folder,"node_modules"));
 writeFileSync(join(folder,"tsconfig.json"),JSON.stringify({compilerOptions:{strict:true,noEmit:true,skipLibCheck:true,target:"ESNext",module:"ESNext",moduleResolution:"bundler"}}));
 writeFileSync(join(folder,"lib/known.ts"),known);
 return folder;
};
const live=checkout("live"),overlay=checkout("overlay");
try{
 writeFileSync(join(overlay,"lib/known.ts"),known+"export const added=1;\n");
 const port=async(request:{files:readonly string[];language:"en"})=>{
  const outcome=await gates.landTypecheckLiveV1({root:live,files:request.files,language:request.language}),rows=baseline.landTypecheckParseV1(outcome.lines)?.rows??[];
  return request.files.map(file=>({file,status:outcome.passed?"passed":"failed",cached:false,diagnostics:rows.filter((row:{file:string})=>row.file===file).map((row:{code:string;message:string;line:number})=>({code:row.code,message:row.message,anchor:baseline.landTypecheckAnchorV1(readFileSync(join(live,file),"utf8"),row.line)}))}));
 };
 const staged=await gates.landTypecheckV1(overlay,["lib/known.ts"],"en"),split=await baseline.landTypecheckSplitV1({lines:staged.lines,root:live,overlay,port,language:"en"});
 console.log("BASELINE stage passed",staged.passed,"\n"+staged.lines.join("\n"),"\nsplit",split?.outcome,"\n"+(split?.lines??[]).join("\n"));
 failed||=staged.passed||split?.outcome!=="passed";
 writeFileSync(join(overlay,"lib/known.ts"),known+'export const added:number="x";\n');
 const worse=await gates.landTypecheckV1(overlay,["lib/known.ts"],"en"),judged=await baseline.landTypecheckSplitV1({lines:worse.lines,root:live,overlay,port,language:"en"});
 console.log("BASELINE with a new error: split",judged?.outcome,"\n"+(judged?.lines??[]).join("\n"));
 failed||=judged?.outcome!=="caused";
}finally{rmSync(live,{recursive:true,force:true});rmSync(overlay,{recursive:true,force:true});}
process.exit(failed?1:0);
