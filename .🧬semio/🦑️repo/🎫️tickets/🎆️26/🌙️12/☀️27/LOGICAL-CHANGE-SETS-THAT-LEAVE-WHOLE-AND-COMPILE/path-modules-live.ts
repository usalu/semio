/** 🔎️ Which `#[path]` files named beside an inline module are missing on live, that is what the corrected closure would newly hold. Usage, from the checkout root: repo tools exec bun -- <this file> <folder with the corrected 🟦️.ts and its 🔣️.json> <file list, separated by zero bytes> */
import {existsSync,readFileSync} from "node:fs";
const rel="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half/🟦️.ts",stage=await import(`${process.argv.at(-2)}/🟦️.ts`),old=await import(`${process.cwd()}/${rel}`);
let files=0,seen=0,gone=0;
for(const path of readFileSync(process.argv.at(-1)!,"utf8").split("\0")){
 if(path===""||!existsSync(path))continue;
 const text=readFileSync(path,"utf8");files++;
 const before=new Set(old.rustReferencesV1(text));
 for(const name of stage.rustReferencesV1(text))if(!before.has(name)){seen++;const target=stage.resolveReferenceV1(path,name);if(target!==undefined&&!stage.excludedPathV1(target)&&!existsSync(target)){gone++;if(!path.includes("🎫️tickets/"))console.log(path.slice(-90),"->",name);}}
}
console.log(files,"files,",seen,"newly seen references,",gone,"of them missing on live");
