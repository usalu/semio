import{readFileSync,readdirSync}from"node:fs";import{resolve}from"node:path";
const root=resolve(import.meta.dir,"../../../../../../.."),p=resolve(root,".cache/b/r/image.json");console.log("receipt",readFileSync(p,"utf8"));
const base=resolve(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage");
for(const rel of ["🧬️schema/🔣️.json","🧹️cleanup/🎛️command/🟦️.ts","🍎️image/🪪️backing/🟦️.ts"]){const s=readFileSync(resolve(base,rel),"utf8");if(rel.endsWith("json"))console.log(JSON.stringify(JSON.parse(s).definitions.ImageReceipt,null,2));else if(rel.includes("cleanup")){console.log(s.slice(0,8000));for(const n of ["function verifyPersistentFacts","async function inspectPersistentReceiver"]){const i=s.indexOf(n);console.log(s.slice(i,i+15000));}}else console.log(s);}
