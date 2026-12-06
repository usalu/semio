/** 🔎️ Stage-restricted type check of staged files in an overlay with the land gate's rules and a 3600 s compiler budget (the stock 600 s times out under host load 50-70): `bun tsc2.ts <overlay> <path>...`. */
import{join}from"node:path";
import{realpathSync}from"node:fs";
const[,,overlay,...paths]=process.argv;
const land=join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land"),build=join(land,"..");
const{landTypecheckPolicyV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const{resolveTypecheckPathsV1,runTypecheckV1,renderTypecheckResultV1,typecheckCacheDirectoryV1}=await import(join(build,"🔬️typecheck/🟦️.ts"));
const real=realpathSync(overlay),rules={...landTypecheckPolicyV1(real),budgetMs:3_600_000},touched=resolveTypecheckPathsV1(real,real,paths,rules);
const result=await runTypecheckV1(real,touched,{paths,json:false,dryRun:false,noImporters:false,allErrors:false,declarations:false,language:"en"},"en",{cacheDirectory:typecheckCacheDirectoryV1(real)},rules);
console.log(result.status);for(const line of renderTypecheckResultV1(result,"en").split("\n").slice(-40))console.log(line.slice(0,400));
