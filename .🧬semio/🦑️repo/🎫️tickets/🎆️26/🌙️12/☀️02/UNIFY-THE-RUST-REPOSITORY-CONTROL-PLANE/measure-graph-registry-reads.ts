import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const graph = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph");
const admission = await import(pathToFileURL(resolve(graph,"🚪️admission/🟦️.ts")).href);
const authority = await import(pathToFileURL(resolve(graph,"🔐️authority/🟦️.ts")).href);
const file = resolve("📋️build-owners.json");
const source = readFileSync(file, "utf8");
const original = admission.readBuildOwnerRegistryTextV1(source);
const runs:number[] = [];
for (let i=0;i<8;i++) {
 const start=performance.now();
 const bytes=readFileSync(file,"utf8");
 if(process.argv[2]==="baseline") authority.requireBuildOwnerRegistryAuthorityV1(original,JSON.parse(bytes));
 else authority.requireBuildOwnerRegistrySourceV1(original,bytes);
 if(i)runs.push(performance.now()-start);
}
console.log(JSON.stringify({owners:original.owners.length,runs,median:runs.sort((a,b)=>a-b)[3]}));
