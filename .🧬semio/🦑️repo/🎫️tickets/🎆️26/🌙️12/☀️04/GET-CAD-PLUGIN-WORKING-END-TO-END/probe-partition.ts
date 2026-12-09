import{readSealedReceiptV1,readSealedSnapshotV1,readSealedLoaderV1,sealedEntryOfV1,sealedPolicyV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts";
import{sealedTreesCoherentV1}from"/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔀️partition/🟦️.ts";
import{Database}from"bun:sqlite";
const root="/Users/ueli/Documents/semio";
const db=new Database(root+"/.🧬semio/🦑️repo/⚡️cache/implementation/partition.sqlite");
for(const row of db.query("select id,current,previous from groups").all() as any[]){
 const groups=[JSON.parse(row.current),...JSON.parse(row.previous)];
 for(const g of groups){
  const rows=[g.door,...g.kernels];const trees:any[]=[];
  for(const p of rows){const e=sealedEntryOfV1(root,p.entry,sealedPolicyV1),r=readSealedReceiptV1(e,p.digest);console.log(p.entry.split("/").slice(-2).join("/"),p.digest.slice(0,8),"receipt",!!r,"loaderMatch",r?.loader===p.loader,"snap",readSealedSnapshotV1(e,p)!==undefined,"loader",readSealedLoaderV1(e,p)!==undefined,"tree",!!r?.tree);trees.push(r?.tree);}
  console.log("coherent",trees.every(Boolean)&&trees.slice(1).every(t=>sealedTreesCoherentV1(trees[0],t)));
 }
}
