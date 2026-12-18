import{readFileSync}from"node:fs";import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../.."),file=resolve(root,"🧰️framework/🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts");console.log(readFileSync(file,"utf8").slice(0,5000));
