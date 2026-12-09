import{rmdirSync,unlinkSync}from"node:fs";
import{createScratchDirectoryV1,removeScratchDirectoryV1}from"../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import{join}from"node:path";
import{createPagedStringTableV1}from"../📄️paged-strings/🟨️.mjs";

let held;
/** 🧵 The process-wide string table behind the columnar witnesses of every closure graph of this process: one open file in owner-stamped managed scratch, unlinked as soon as the platform permits, so the strings of witnesses are paged out of the heap instead of held once per graph.
 * @see ../🧱️columnar-witness/🟨️.mjs */
export function processWitnessStringsV1(){
 if(held!==undefined)return held;
 const directory=createScratchDirectoryV1("witness"),file=join(directory,"strings.bin");
 let table;try{table=createPagedStringTableV1({file});}catch(error){removeScratchDirectoryV1(directory);throw error;}
 try{unlinkSync(file);rmdirSync(directory);}catch{}
 process.once("exit",()=>{try{table.close({remove:true});}catch{}try{removeScratchDirectoryV1(directory);}catch{}});
 return held=table;
}
