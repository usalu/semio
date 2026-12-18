import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const dir=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release");
const release=await import(resolve(dir,"🟦️.ts"));if(typeof release.prepareFrozenRepoReleaseCutV1!=="function")throw Error("Release entry unavailable");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",resolve(dir,"🧪️tests/storage-preflight.test.ts")],{cwd:root,stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
