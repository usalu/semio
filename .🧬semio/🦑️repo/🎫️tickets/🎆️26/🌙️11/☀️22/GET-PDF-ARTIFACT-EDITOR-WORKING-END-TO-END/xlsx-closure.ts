import {readFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve(process.argv[2]!);
const source=resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts");
const {readRustSourceClosureV1,rustSourceCountsV1}=await import(pathToFileURL(source).href);
const manifest=join(root,"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml");
const inputs=await readRustSourceClosureV1([join(dirname(manifest),"../../🦀️.rs")],root,[],async(path:string)=>{try{return await readFile(path)}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
process.stdout.write(JSON.stringify(rustSourceCountsV1(inputs))+"\n");
