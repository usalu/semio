/** 🧾️ Checks canonical DIN snapshot, mutation and sparse diff fixture readers. */
import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import Ajv from "ajv";

const root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any";
const schema = await Bun.file(join(root,"🧬️schema/📸️snapshot/🔣️.json")).json();
const { parseDin18599Snapshot } = await import(join(process.cwd(),root,"🧬️schema/📸️snapshot/🟦️.ts"));
const { parseDin18599Mutation } = await import(join(process.cwd(),root,"🧬️schema/🧬️mutations/🟦️.ts"));
const { parseDin18599Diff } = await import(join(process.cwd(),root,"🧬️schema/🔺️diff/🟦️.ts"));
const validate = new Ajv({strict:false,allErrors:true}).compile(schema);
const failures: string[] = [];
const counts = {snapshot:0,mutation:0,diff:0};
let expectedRejections = 0;
async function visit(dir:string):Promise<void> {
 for(const entry of await readdir(dir,{withFileTypes:true})) {
  const file=join(dir,entry.name);
  if(entry.isDirectory()) {await visit(file);continue}
  const kind=entry.name.endsWith(".before.json")||entry.name.endsWith(".after.json")?"snapshot":entry.name.endsWith(".mutation.json")?"mutation":entry.name.endsWith(".diff.json")?"diff":null;
  if(!kind) continue;
  counts[kind]++;
  try {
   const value=JSON.parse(await readFile(file,"utf8"));
   const parsed=kind==="snapshot"?parseDin18599Snapshot(value):kind==="mutation"?parseDin18599Mutation(value):parseDin18599Diff(value);
   if(kind==="mutation" && file.includes("🚫rule")) throw Error("invalid rule input was accepted");
   if(kind==="snapshot"&&!validate(value)) throw Error(JSON.stringify(validate.errors));
   if(!isDeepStrictEqual(parsed,value)) throw Error("reader output differs");
  } catch(error) {
   if(kind==="mutation" && file.includes("🚫rule") && String(error).includes(" is outside ")) {
    const outcome=JSON.parse(await readFile(file.replace(".mutation.json",".outcome.json"),"utf8"));
    if(outcome.status==="rejected" && outcome.code==="mutation.invariant") {expectedRejections++;continue}
   }
   failures.push(file+": "+String(error));
  }
 }
}
await visit(join(root,"🧪️tests/🧫️fixtures/🧬️mutations"));
const categories:Record<string,number>={};
for(const failure of failures){const reason=failure.split(": Error: ").at(-1)!.split(":")[0]!;categories[reason]=(categories[reason]??0)+1}
console.log(JSON.stringify({counts,expectedRejections,categories,renewablesFailures:failures.filter(x=>x.includes("update-renewables")).slice(0,12),failures:failures.slice(0,3),failureCount:failures.length},null,2));
if(failures.length) process.exitCode=1;
