import {readFile,access} from "node:fs/promises";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
const cut="/Users/ueli/.l/3f08/s/repo",name="semio-framework-value-native-decoding-retirement",cad="✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/📦️packages/🦀️rust/📋️project.json",scenario="✏️s/🔌️plugins/📐️cad/🧪️tests/⏪️time-travel/🟦️.ts",sub="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🟦️.ts";
const sha=async(path:string)=>createHash("sha256").update(await readFile(path)).digest("hex");const project=JSON.parse(await readFile(resolve(cut,cad),"utf8"));await access(resolve(cut,scenario));
const files=["Cargo.toml","Cargo.lock","🧰️framework/Cargo.toml","🧰️framework/Cargo.lock","🌎️hub/Cargo.lock"],refs:Record<string,number>={};for(const file of files)refs[file]=(await readFile(resolve(cut,file),"utf8")).split(name).length-1;
console.log(JSON.stringify({name:project.name,targets:{build:project.targets.build,test:project.targets.test,browser:project.targets["test-browser-acceptance"]},scenarioPresent:true,retiredReferences:refs,substrate:{cut:await sha(resolve(cut,sub)),live:await sha(resolve(sub))}}));
