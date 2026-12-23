/** 🔎️ Prints the findings of the lock-sync and dangling-imports gates of `repo land` for an already built scratch overlay: `bun <this> <overlay> <stage>`. */
import {existsSync,readdirSync,statSync,readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";

const [overlay,stage]=process.argv.slice(2) as [string,string],tree=join(stage,"tree");
const walk=(directory:string):string[]=>readdirSync(directory).flatMap(name=>{const path=join(directory,name);return statSync(path).isDirectory()?walk(path):[relative(tree,path)];});
const files=walk(tree),library=resolve(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),load=(path:string)=>import(join(library,path));
console.log("staged",files.length,"not in overlay",files.filter(file=>!existsSync(join(overlay,file))||!readFileSync(join(overlay,file)).equals(readFileSync(join(tree,file)))).length);
const gates=await load("🏗️build/🚉️land/🔬️gates/🟦️.ts"),json=await load("🏗️build/🚉️land/🧾️json-reach/🟦️.ts"),typecheck=await load("🏗️build/🔬️typecheck/🟦️.ts"),lock=await load("⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts");
console.log("lock-sync overlay",lock.javascriptStaleLockTextsV1(overlay,["en"]).map((line:string)=>line.slice(0,200)));
console.log("lock-sync live",lock.javascriptStaleLockTextsV1(process.cwd(),["en"]).length);
const cache=typecheck.typecheckCacheDirectoryV1(overlay),changeset={entries:files.map(path=>({path,op:"write",area:path.split("/")[0]}))};
const scripts:string[]=gates.landCheckedScriptsV1(overlay,changeset,cache),changed=files.filter(file=>file.endsWith(".json"));
const readers:string[]=changed.length?typecheck.typecheckImportersV1(overlay,changed,cache,gates.landTypecheckPolicyV1(overlay)).filter((file:string)=>existsSync(resolve(overlay,file))):[];
const reached=[...new Set([...scripts,...readers])].sort();
console.log("scripts",scripts.length,"readers",readers.length);
for(const [name,rows] of [["json-reach",json.landJsonReachV1(overlay,reached)],["missing-json",json.landMissingJsonFilesV1(overlay,reached)],["dangling",gates.landDanglingImportsV1(overlay,scripts)]] as const)console.log(name,rows.length,rows.slice(0,8));
