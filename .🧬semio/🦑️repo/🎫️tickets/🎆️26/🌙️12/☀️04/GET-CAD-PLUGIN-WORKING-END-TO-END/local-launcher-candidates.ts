import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),generationRoot=join(process.env.HOME!,".local/share/semio/repo/g");
const {greenContractsV1}=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts");
const capacity=readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json"));
for(const name of readdirSync(generationRoot))try{const binary=readFileSync(join(generationRoot,name,"repo"));console.log(JSON.stringify({generation:name,embedsCurrent:greenContractsV1(root,binary)!==undefined,embedsCapacity:binary.indexOf(capacity)>=0}));}catch(error){console.log(JSON.stringify({generation:name,error:String(error)}));}
