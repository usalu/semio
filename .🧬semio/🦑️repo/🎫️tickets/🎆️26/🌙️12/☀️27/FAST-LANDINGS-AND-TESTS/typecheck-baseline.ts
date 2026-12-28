/** ⚖️ Type-checks the scripts of a stage that exist without it, with their importers, in an overlay that holds live: which errors are there without the stage? Usage: bun typecheck-baseline.ts <overlay> <stage> */
import {existsSync,readFileSync} from "node:fs";import {join} from "node:path";
const root=process.cwd(),[overlay,stage]=process.argv.slice(2),{landTypecheckV1}=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts");
const paths=Object.keys(JSON.parse(readFileSync(join(stage!,"stage.json"),"utf8")).bases).filter(path=>/\.(ts|mts|mjs|tsx)$/u.test(path)&&existsSync(join(overlay!,path)));
console.log("files",paths.length);const result=await landTypecheckV1(overlay!,paths,"en");for(const line of (result.tail??result.lines.join("\n")).split("\n"))console.log(line);console.log("passed",result.passed);process.exit(0);
