/** 🔁️ Replays the typecheck gate of FR1d from B040812 through the new classifier with the real live baseline: `bun replay.ts <overlay> <record.json> <state-dir>`. */
import{readFileSync}from"node:fs";
import{join}from"node:path";
const[,,overlay,record,state]=process.argv;
process.env.SEMIO_MACHINE_STATE_DIRECTORY=state;
const land=join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land");
const{landTypecheckBaselineV1,landTypecheckSplitV1}=await import(join(land,"📒️baseline/🔬️typecheck/🟦️.ts"));
const{landTypecheckPolicyV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const{resolveTypecheckPathsV1,runTypecheckV1,renderTypecheckResultV1,typecheckCacheDirectoryV1}=await import(join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🟦️.ts"));
const landTypecheckLiveV1=async(request:{root:string;files:readonly string[];language:"en"|"de";signal?:AbortSignal})=>{
 const rules={...landTypecheckPolicyV1(request.root),budgetMs:3_600_000},touched=resolveTypecheckPathsV1(request.root,request.root,request.files,rules),result=await runTypecheckV1(request.root,touched,{paths:request.files,json:false,dryRun:false,noImporters:true,allErrors:false,declarations:false,language:request.language},request.language,{cacheDirectory:typecheckCacheDirectoryV1(request.root),signal:request.signal},rules);
 return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,request.language).split("\n")};
};
const text=readFileSync(record,"utf8"),document=JSON.parse(text.slice(text.indexOf("{")));
const gate=document.results.find((row:{id:string})=>row.id==="FR1d").gates.find((row:{id:string})=>row.id==="typecheck");
const port=landTypecheckBaselineV1({root:overlay,run:landTypecheckLiveV1});
const found=await landTypecheckSplitV1({lines:gate.detail,root:overlay,overlay,port,language:"en",notice:line=>console.error(line)});
console.log(JSON.stringify({recordedStatus:gate.status,passed:found?.passed,refused:found?.refused,preexisting:found?.preexisting,warnings:found?.warnings.map((line:string)=>line.slice(0,160)),reasons:[...new Set(found?.lines.map((line:string)=>line.slice(line.lastIndexOf(" [")).slice(0,300)))],unreadable:found===undefined},null,1));
