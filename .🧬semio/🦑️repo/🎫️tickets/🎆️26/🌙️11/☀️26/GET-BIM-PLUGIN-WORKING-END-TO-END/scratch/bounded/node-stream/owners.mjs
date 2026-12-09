import{mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{openOwnerSpillV1}from"../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🪶️bounded/💾️owner-spill/🟨️.mjs";

/** 🧺 The owner entries of a part read as the consumers (`announceWithheldProjectsV1`, the generation state, the load) see them: `{name, root, nativeRoot, config, tag, reads, node, nodeRows}`, with `node` the neutral node. `entryOf(name, node)` makes the entry of one owner from its neutral node (the caller's closure over its tags, configs, edge reads and row lists). The batches of `batches` (async iterable of arrays of `[name, neutralNode]`, as `streamTailV1` yields them) are consumed in one pass: each neutral node is written to a spill file and only the entry without its node stays resident, with `node` as an enumerable accessor that parses the node back when it is read (and keeps nothing; `onParse(name)` is called per parse) and the names of its targets as the non-enumerable `targetNames`, so nobody parses a node only to list its targets. The result is an array in the order of the stream, so `length`, `map`, `filter`, iteration and spreads work as on the eager list; `close()` removes the spill file. */
export async function lazyOwnerEntriesV1({batches,entryOf,directory=mkdtempSync(join(tmpdir(),"semio-owners-")),onParse=()=>{}}){
 const spill=openOwnerSpillV1({file:join(directory,"owners.bin")}),entries=[];
 const close=()=>{try{spill.close({remove:true});}catch{}try{rmSync(directory,{recursive:true,force:true});}catch{}};
 try{
  for await(const batch of batches)for(const[name,node]of batch){
   const entry=entryOf(name,node),{node:_node,...rest}=entry;
   if(entry.node===undefined)entries.push(entry);
   else{spill.spill(name,entry.node);const lazy={...rest};Object.defineProperty(lazy,"targetNames",{value:Object.keys(entry.node.targets??{}),enumerable:false});Object.defineProperty(lazy,"node",{enumerable:true,configurable:true,get:()=>{onParse(name);return spill.take(name);}});entries.push(lazy);}
  }
 }catch(error){close();throw error;}
 Object.defineProperty(entries,"close",{value:close,enumerable:false});
 return entries;
}
