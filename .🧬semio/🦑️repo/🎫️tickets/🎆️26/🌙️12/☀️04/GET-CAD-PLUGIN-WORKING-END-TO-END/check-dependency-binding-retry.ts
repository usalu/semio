import { resolve } from "node:path";

const root=resolve(import.meta.dir,"../../../../../../..");
const dependencies=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies");
const suites=[
 ["💾️storage/🧪️tests/⏭️resume-published/🟦️.ts", "publication|endpoint|canonical binding|refused exact|interrupted run"],
 ["🧾️incremental/🧪️tests/🟦️.ts", "incremental decisions|exact descriptor refusal"],
] as const;
for(const [file,filter] of suites) {
 const child=Bun.spawn([process.execPath,"test","--max-concurrency=1","--test-name-pattern",filter,resolve(dependencies,file)],{
  cwd:root,stdout:"inherit",stderr:"inherit",
 });
 const code=await child.exited;
 if(code!==0)process.exitCode=code;
}
