import {mkdirSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root=join(import.meta.dir,"🗑️generated","semio-inventory-probe");mkdirSync(join(root,"src"),{recursive:true});writeFileSync(join(root,"src","a.ts"),"export const a=1;\n");
const {semioInventoryV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts")).href);
console.log(JSON.stringify({root,expected:["src/a.ts"],actual:await semioInventoryV1(root)}));
