/** 📏️ Measures the land type check gate on one stage in an overlay: `bun measure.ts <overlay> before|after <label> <path>...` (before = the gate as it was, `🔬️gates/before.ts`; after = the gate with progress and the warm state). Prints one JSON line. */
import{join}from"node:path";
import{loadavg}from"node:os";
const[,,overlay,variant,label,...paths]=process.argv;
const gate=join(overlay,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates",variant==="before"?"before.ts":"🟦️.ts");
const{landTypecheckV1}=await import(gate);
const begin=Date.now(),lines:string[]=[],load0=loadavg()[0];
let outcome:{passed:boolean;lines:string[]}|undefined,failure:string|undefined;
try{outcome=await landTypecheckV1(overlay,paths,"en",undefined,(line:string)=>lines.push(line),variant==="before"?undefined:"/Users/ueli/Documents/semio");}catch(error){failure=String((error as Error).message??error).slice(0,300);}
console.log(JSON.stringify({label,variant,seconds:Math.round((Date.now()-begin)/100)/10,loadStart:load0,loadEnd:loadavg()[0],passed:outcome?.passed,failure,notices:lines.slice(0,6),tail:outcome?.lines.slice(-3).map(line=>line.slice(0,200))}));
