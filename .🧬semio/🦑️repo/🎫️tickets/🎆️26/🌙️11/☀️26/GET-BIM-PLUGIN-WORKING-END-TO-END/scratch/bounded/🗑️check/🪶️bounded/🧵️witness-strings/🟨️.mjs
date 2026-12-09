import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{createPagedStringTableV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/📄️paged-strings/🟨️.mjs";

let held;
/** 🧵 The process-wide string table behind the columnar witnesses of every closure graph of this process: one file in the temporary directory, removed when the process exits, so the strings of witnesses are paged out of the heap instead of held once per graph.
 * @see ../🧱️columnar-witness/🟨️.mjs */
export function processWitnessStringsV1(){
 if(held!==undefined)return held;
 const directory=mkdtempSync(join(tmpdir(),"semio-witness-")),table=createPagedStringTableV1({file:join(directory,"strings.bin")});
 process.once("exit",()=>{try{table.close({remove:true});}catch{}try{rmSync(directory,{recursive:true,force:true});}catch{}});
 return held=table;
}
