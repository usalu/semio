import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../..");
const file=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/existing-selection.test.ts");
const {existingRepositoryPartitionSelectionV1}=await import(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
for(const name of["r","p"])console.log(name,existingRepositoryPartitionSelectionV1(resolve(root,".cache/b",name))?.backend??"new");
const child=Bun.spawn([process.execPath,"test","--max-concurrency=1",file],{cwd:root,stdout:"inherit",stderr:"inherit"});process.exitCode=await child.exited;
