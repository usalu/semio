import {landTypecheckV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
const [overlay,...paths]=process.argv.slice(2);
const result=await landTypecheckV1(overlay!,paths,"en");
console.log(result.passed?"PASSED":"FAILED");
console.log(result.lines.join("\n"));
process.exit(result.passed?0:1);
