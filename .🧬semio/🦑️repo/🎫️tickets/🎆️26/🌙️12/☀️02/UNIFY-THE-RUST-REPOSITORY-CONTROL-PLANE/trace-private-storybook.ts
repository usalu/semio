import {resolve,join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),cut=resolve(root,".cache/s/1face312a068"),base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",build=base+"/🏗️build";
const a=await import(pathToFileURL(join(cut,base,"⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts")).href);
const registry=await Bun.file(join(cut,"🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json")).json();
const entries=[registry.implementation.entries.build.script,build+"/⌨️command/⚙️runtime/🟦️.ts",build+"/📜️script.ts",build+"/⌨️command/📦️dependencies/🟦️.ts",build+"/⌨️command/🏃️task/🟦️.ts"];
const missing=new Map<string,string[]>();
for(const entry of entries){const c=await a.captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(60000),{installed:true});for(const row of c.manifest.sources){if(!await Bun.file(join(cut,row.path)).exists()){const names=missing.get(row.path)??[];names.push(entry);missing.set(row.path,names);}}}
console.log(JSON.stringify({missing:[...missing.keys()].sort(),count:missing.size}));
