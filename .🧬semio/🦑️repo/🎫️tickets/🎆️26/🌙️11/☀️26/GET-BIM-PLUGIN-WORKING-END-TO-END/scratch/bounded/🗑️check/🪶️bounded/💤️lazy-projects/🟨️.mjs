import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{openOwnerSpillV1}from"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/scratch/bounded/🗑️check/🪶️bounded/💾️owner-spill/🟨️.mjs";

/** 💤 The project nodes of the owners a read finished, kept out of the heap until somebody reads them: `release(projects, name)` spills `projects[name]` to the segment file of this read and leaves an accessor in its place that parses the node on first access and then holds it as an ordinary property, so code that reads, spreads, serializes, assigns or deletes `projects[name]` sees what it saw before. A read of 1149 owners holds the nodes of the owners it is still reading, not of every owner it took.
 * @see ../💾️owner-spill/🟨️.mjs
 * @see ./🧪️tests/lazy-projects.test.ts */
export function createLazyProjectsV1({directory=mkdtempSync(join(tmpdir(),"semio-projects-")),remove=true}={}){
 const spill=openOwnerSpillV1({file:join(directory,"projects.bin")});let spilled=0,materialized=0;
 const close=()=>{try{spill.close({remove:true});}catch{}if(remove)try{rmSync(directory,{recursive:true,force:true});}catch{}};
 if(remove)process.once("exit",close);
 return Object.freeze({
  release(projects,name){
   const value=projects[name];if(value===null||typeof value!=="object")return false;
   const key=name;spill.spill(key,value);spilled++;
   Object.defineProperty(projects,name,{configurable:true,enumerable:true,get(){const node=spill.take(key);materialized++;Object.defineProperty(projects,name,{configurable:true,enumerable:true,writable:true,value:node});return node;},set(node){Object.defineProperty(projects,name,{configurable:true,enumerable:true,writable:true,value:node});}});
   return true;
  },
  stats:()=>({spilled,materialized,resident:spill.residentBytes(),segment:spill.segmentBytes()}),
  close,
 });
}
