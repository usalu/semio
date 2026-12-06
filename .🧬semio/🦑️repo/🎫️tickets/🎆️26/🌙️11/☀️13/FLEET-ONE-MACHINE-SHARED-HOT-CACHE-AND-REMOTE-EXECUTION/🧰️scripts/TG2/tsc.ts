/** 🔎️ Stage-restricted type check of the staged files in an overlay with the gate of the land: `bun tsc.ts <overlay> <path>...`. */
import{join}from"node:path";
const[,,overlay,...paths]=process.argv;
const{landTypecheckV1}=await import(join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts"));
const result=await landTypecheckV1(overlay,paths,"en");
console.log(result.passed?"PASSED":"FAILED");for(const line of result.lines.slice(-40))console.log(line.slice(0,400));
