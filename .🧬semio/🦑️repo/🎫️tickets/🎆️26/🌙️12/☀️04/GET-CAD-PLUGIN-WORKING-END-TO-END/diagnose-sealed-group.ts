import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root=process.cwd();
const build=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const sealed=await import(pathToFileURL(join(build,"🏛️sealed/🟦️.ts")).href);
const retention=await import(pathToFileURL(join(build,"🏛️sealed/🔀️partition/📌️retention/🟦️.ts")).href);
const selection=await import(pathToFileURL(join(build,"⌨️command/🧭️selection/🟦️.ts")).href);
const store=sealed.sealedStoreDirectoryV1(root);
const pointers=readdirSync(store,{withFileTypes:true}).filter(row=>row.isDirectory()&&/^[a-f0-9]{16}$/u.test(row.name)).flatMap(row=>{
 try{const pointer=sealed.sealedPointerOfV1(JSON.parse(readFileSync(join(store,row.name,"current.json"),"utf8")));return pointer?[pointer]:[];}catch{return [];}
});
const door=pointers.find(pointer=>pointer.entry===selection.repositoryCommandKernelKeyV1(join(build,"🏛️sealed/🚪️entry/🟦️.ts")));
if(!door)throw Error("Current sealed door pointer is absent");
const kernels=pointers.filter(pointer=>pointer!==door);
const group=retention.partitionGroupV1(door,kernels);
const problem=retention.partitionUnusableV1(root,group);
if(process.argv.includes("--acquire")){
 if(problem)throw Error(JSON.stringify(problem));
 const admitted=retention.acquirePartitionGroupV1(root,door.entry,kernels.map(pointer=>pointer.entry),group);
 try{console.log(JSON.stringify({acquired:admitted.group.door.digest,missing:admitted.missing}));}
 finally{retention.releasePartitionPinV1(root,admitted.token);}
}
console.log(JSON.stringify({door:door.digest,kernels:kernels.length,problem:problem??null,configuration:selection.repositoryCommandKernelV1(["run","repo-cache-reset:cache-reset-rust","--source=live"],process.env).kind}));
