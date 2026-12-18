import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const file=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️strict.test.ts");
const readiness=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts"));if(typeof readiness.publishProcessMatrixReadinessV1!=="function")throw Error("Readiness entry unavailable");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",file],{cwd:root,stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
