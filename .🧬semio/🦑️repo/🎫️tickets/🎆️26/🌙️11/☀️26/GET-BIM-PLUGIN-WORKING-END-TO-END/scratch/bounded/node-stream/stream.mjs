/** 🌊 Streaming assembly of the neutral owners of a read: the tail of a part read turns every merged project node into its neutral form (`neutralize`) and lists the owners. Done eagerly (`assembleOwnersEagerV1`, the current code) the merged nodes and their neutral copies are both resident for the whole closure. `streamNeutralOwnersV1` reads one node at a time from the spilled store (`read(name)` returns the node without keeping it), neutralizes it, groups the neutral owners into batches whose estimated size stays within `budgetBytes` (a batch always holds at least one owner) and yields each batch, so the consumer (the save, the row log) can write it out and let it go: the resident set is one batch, not the closure. The output, concatenated, equals the eager output exactly (same order, same values).
 * @see ./vectors/oracle-node-batches.py */

/** 📦 The batches of a list of estimated sizes: greedy in order, a batch closes when the next size would take it past the budget, and an oversized owner is a batch of its own. Pure. */
export function planNodeBatchesV1(sizes,budgetBytes){
 const batches=[];let current=[],used=0;
 for(let at=0;at<sizes.length;at++){
  const size=sizes[at];
  if(current.length>0&&used+size>budgetBytes){batches.push(current);current=[];used=0;}
  current.push(at);used+=size;
 }
 if(current.length>0)batches.push(current);
 return batches;
}

/** 🧱 The current assembly of the neutral owners: every node neutralized into one new object (`neutral`), in the order of `projects`. */
export function assembleOwnersEagerV1(projects,neutralize){
 return Object.fromEntries(Object.entries(projects).map(([name,project])=>[name,{...project,targets:Object.fromEntries(Object.entries(project.targets??{}).map(([target,value])=>[target,neutralize(value,`${name}:${target}`)]))}]));
}

/** 🌊 The same owners as batches: `names` in order, `read(name)` the merged node (not kept), `estimate(node)` its size in bytes (cheap, no serialization of the whole node needed), `neutralize` as in the eager form. Yields arrays of `[name, neutralNode]`. The batch boundary is decided while reading (a node enters the batch that has room, else opens the next), which equals {@link planNodeBatchesV1} over the same sizes. Cancels at the next batch when `signal` aborts. */
export async function* streamNeutralOwnersV1({names,read,neutralize,estimate,budgetBytes,signal}){
 let batch=[],used=0;
 for(const name of names){
  signal?.throwIfAborted();
  const project=read(name),size=estimate(project);
  if(batch.length>0&&used+size>budgetBytes){yield batch;batch=[];used=0;await new Promise(resolve=>setImmediate(resolve));signal?.throwIfAborted();}
  batch.push([name,{...project,targets:Object.fromEntries(Object.entries(project.targets??{}).map(([target,value])=>[target,neutralize(value,`${name}:${target}`)]))}]);
  used+=size;
 }
 if(batch.length>0)yield batch;
}
