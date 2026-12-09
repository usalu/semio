import type {SealedTreeV1} from "../🟦️.ts";

/** 🤝️ The first path on which two authenticated captures disagree (a file of another content, a directory or listing of another stamp, a path one holds and the other found absent), `undefined` when they agree wherever their source and filesystem observations overlap. Pure.
 * @see ../🧪️tests/🔀️partition/🟦️.ts */
export function sealedTreesIncoherenceV1(left:SealedTreeV1,right:SealedTreeV1):string|undefined{
 const clash=(a:readonly (readonly string[])[],b:readonly (readonly string[])[])=>{const rows=new Map(a.map(([path,...rest])=>[path,JSON.stringify(rest)]));return b.find(([path,...rest])=>rows.has(path)&&rows.get(path)!==JSON.stringify(rest))?.[0];};
 const differing=clash(left.files.map(([path,hash])=>[path,hash]),right.files.map(([path,hash])=>[path,hash]))??clash(left.directories,right.directories)??clash(left.listings,right.listings);
 if(differing!==undefined)return differing;
 const present=(tree:SealedTreeV1)=>new Set([...tree.files.map(row=>row[0]),...tree.directories.map(row=>row[0]),...tree.listings.map(row=>row[0])]);
 const a=present(left),b=present(right);return left.absent.find(path=>b.has(path))??right.absent.find(path=>a.has(path));
}

/** 🤝️ Requires both authenticated captures to agree wherever their source and filesystem observations overlap. */
export const sealedTreesCoherentV1=(left:SealedTreeV1,right:SealedTreeV1):boolean=>sealedTreesIncoherenceV1(left,right)===undefined;
