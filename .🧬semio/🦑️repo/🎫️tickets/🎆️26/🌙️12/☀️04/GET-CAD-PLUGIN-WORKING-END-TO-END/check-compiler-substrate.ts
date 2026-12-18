import {resolve} from "node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const file=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🧪️tests/🟦️.test.ts");
const compiler=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts"));
if(typeof compiler.withRepositoryCompilerStoreV1!=="function")throw Error("Compiler entry unavailable");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",file],{cwd:root,stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
