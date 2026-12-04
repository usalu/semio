import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const root=resolve(process.argv[2]??process.cwd());
const base=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget");
for(const [file,expected] of [["🟦️.ts","3aee147fe46345186300cd1332ca1b3d116000f996ea709d26164ed8b77f584e"],["🔣️policy.json","14f828182c08213f7bc19f1d44962e21e9013df65a40049b41d9f71b228bff7a"],["🧬️schema/🔣️.json","dd6c476b1bda0a06a808d6a3703832fddc543f9fab3af4a9eb7ebe75fc806942"]])if(createHash("sha256").update(readFileSync(resolve(base,file))).digest("hex")!==expected)throw Error(`Reference input changed: ${file}`);
const policy=JSON.parse(readFileSync(resolve(base,"🔣️policy.json"),"utf8"));
const cases=JSON.parse(readFileSync(new URL("./budget-reader-cases.json",import.meta.url),"utf8")).cases;
const {readRepositoryCacheBudgetV1}=await import(pathToFileURL(resolve(base,"🟦️.ts")).href);
const results=[];
for(const row of cases){
 const value=structuredClone(policy);
 for(const [path,replacement] of row.set){const keys=path.split(".");let target=value;for(const key of keys.slice(0,-1))target=target[key];target[keys.at(-1)]=replacement;}
 let budget;try{budget=readRepositoryCacheBudgetV1(value,row.existing);}catch{}
 if(Boolean(budget)!==row.accepted)throw Error(`${row.id}: expected accepted=${row.accepted}`);
 results.push({id:row.id,accepted:!!budget,...budget?{budget}:{}});
}
process.stdout.write(JSON.stringify({version:1,results},null,2)+"\n");
