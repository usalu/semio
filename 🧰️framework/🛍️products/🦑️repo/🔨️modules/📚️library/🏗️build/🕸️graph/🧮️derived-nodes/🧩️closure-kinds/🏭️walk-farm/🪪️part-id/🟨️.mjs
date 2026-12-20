import{createHash}from"node:crypto";
import{rowKeyV1}from"../../../../🕰️generations/🧮️fact-rows/🟨️.mjs";

const partIds=new WeakMap();
/** 🪪️ The identity of one part of a closure's support (the rows one module node observed, or the rows of one shared computation): the digest of its row keys, kept per array, so a part shared by thousands of closures is identified once. A leaf of the farm: the settler needs only this function and must not reach the farm and the graph inference its children run. The settler and the walk children use this one function, so a child names a part the parent already holds by its id alone. */
export function partIdOfV1(rows){
 let id=partIds.get(rows);
 if(id===undefined){const hash=createHash("sha256");for(const row of rows)hash.update(rowKeyV1(row)).update("\n");id=hash.digest("hex").slice(0,20);partIds.set(rows,id);}
 return id;
}
