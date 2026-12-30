import{join,resolve}from"node:path";
/** 🩹️ One run of the pointer repair on this checkout's store, under the build, writer and bindings leases. */
const workspace=resolve(import.meta.dir,"../../../../../../../../.."),caching=join(workspace,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching"),dependencies=join(caching,"🚀️bootstrap/📦️dependencies");
const{repairDependencyPointersV1}=await import(join(dependencies,"🩹️pointer-repair/🟦️.ts")),glue=await import(join(dependencies,"🚦️concurrent/💾️storage/🟦️.ts")),{concurrentTextV1}=await import(join(dependencies,"🚦️concurrent/🟦️.ts")),{repositoryLeaseDirectoryV1}=await import(join(caching,"💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
const store=join(workspace,".cache/b/d/m"),identity=glue.concurrentStoreIdentityV1(store),signal=new AbortController().signal,leases:{release():unknown}[]=[];
try{
 for(const[kind,name]of[["build",identity],["writer",identity],["bindings",workspace]]as const)leases.push((await glue.acquireConcurrentLeaseV1(kind,name,"exclusive",glue.concurrentLeasePortsV1(repositoryLeaseDirectoryV1(workspace),undefined,signal,undefined,()=>{}),60_000))!);
 let last=Date.now();
 const result=await repairDependencyPointersV1(store,workspace,{control:{check:()=>signal.throwIfAborted(),tick:async(work:number)=>{if(Date.now()-last>5000){last=Date.now();console.log("sealing: "+work+" entries");}await new Promise(done=>setImmediate(done));}},checkpoint:()=>signal.throwIfAborted(),yieldContinuation:async()=>{await new Promise(done=>setImmediate(done));},say:(name:string,values:Record<string,string>)=>{for(const language of["en","de"])console.log(concurrentTextV1(language,name,values));}});
 console.log(JSON.stringify(result));
}finally{for(const lease of leases.reverse())await lease.release();}
