import{readdirSync,realpathSync}from"node:fs";
import{join,resolve}from"node:path";
/** 🧹️ Plans, and with --apply runs, one collection restricted to the five generations named here. */
const workspace=resolve(import.meta.dir,"../../../../../../../../.."),caching=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching"),dependencies=join(caching,"🚀️bootstrap/📦️dependencies");
const{collectUnpinnedDependencyGenerationsV1}=await import(join(dependencies,"♻️collection/🟦️.ts")),glue=await import(join(dependencies,"🚦️concurrent/💾️storage/🟦️.ts")),{repositoryLeaseDirectoryV1}=await import(join(caching,"💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
const store=join(workspace,".cache/b/d/m"),signal=new AbortController().signal,directory=repositoryLeaseDirectoryV1(workspace),identity=glue.concurrentStoreIdentityV1(store);
const wanted=["82ef46a3","ec0f0054","1b92c742","f8eaebda","ba27e1c3"],names=readdirSync(join(store,"j")),only=new Set(wanted.map(prefix=>names.find(name=>name.startsWith(prefix))!));
const result=await collectUnpinnedDependencyGenerationsV1(store,{dryRun:!process.argv.includes("--apply"),signal,only,acquire:async(key:string)=>{const lease=await glue.tryConcurrentPinExclusiveV1(directory,identity,key,undefined,signal);return lease===null?null:{release:()=>void lease.release()};}});
console.log(JSON.stringify(result,(key,value)=>key==="pins"?value?.filter((row:{key:string})=>only.has(row.key)):value,1));
