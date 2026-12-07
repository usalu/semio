/** 🔎️ Runs the land type check gate on named files of an overlay without a live root (plain compile, no background seed): `bun check-files.ts <overlay> <path>...`. Prints the verdict and the lines. */
import{join}from"node:path";
const[,,overlay,...paths]=process.argv;
const{landTypecheckV1}=await import(join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts"));
const outcome=await landTypecheckV1(overlay,paths,"en",undefined,(line:string)=>console.log("notice",line));
console.log(JSON.stringify({passed:outcome.passed,lines:outcome.lines.slice(0,40).map((line:string)=>line.slice(0,300))},null,1));
