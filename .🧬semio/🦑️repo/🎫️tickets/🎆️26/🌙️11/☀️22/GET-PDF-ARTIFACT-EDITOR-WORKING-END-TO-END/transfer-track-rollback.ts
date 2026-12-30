import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const file="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx";
const source=readFileSync(file,"utf8"),a=source.indexOf("  const trackDocumentTransfer ="),b=source.indexOf("  /** 🎯️ The focused document",a);
assert.ok(a>=0&&b>a);
const code=new Bun.Transpiler({loader:"ts"}).transformSync(source.slice(a,b));
for (const persistent of [false,true]) {
 const rows={current:new Map()}, snapshots:any[]=[];let calls=0;
 const publish=()=>{snapshots.push([...rows.current.keys()]);if(persistent||calls++===0)throw Error("observer failed")};
 const track=new Function("crypto","documentTransfersRef","publishDocumentTransfers",code+"\nreturn trackDocumentTransfer;")({randomUUID:()=>"task"},rows,publish);
 assert.throws(()=>track("ordinary.pdf","pdf"),/observer failed/);
 assert.equal(rows.current.size,0);
 assert.deepEqual(snapshots.at(-1),[]);
}
console.log("actual extracted transfer owner: failed initial publish rolls back task and projection");
