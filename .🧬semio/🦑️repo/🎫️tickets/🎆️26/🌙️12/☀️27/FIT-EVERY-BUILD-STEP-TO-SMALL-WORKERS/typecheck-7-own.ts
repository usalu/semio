/** 🔬️ A real check through stage A's own path with its own booking (no outer grant): `landTypecheckV1`'s run over the TypeScript files of the stage, without the importer search. Usage: bun typecheck-7-own.ts <mirror of stage A> <stage A>. */
import {readFileSync} from "node:fs";
import {join} from "node:path";

const mirror=process.argv[2]!,stage=process.argv[3]!,library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const gates=await import(join(mirror,library,"🏗️build/🚉️land/🔬️gates/🟦️.ts"));
const own=Object.keys((JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")) as {bases:object}).bases).filter(path=>path.endsWith(".ts"));
const outcome=await gates.landTypecheckLiveV1({root:mirror,files:own,language:"en"});
console.log("GATE own sources",own.length,"passed",outcome.passed,"\n"+outcome.lines.join("\n"));
process.exit(outcome.passed?0:1);
