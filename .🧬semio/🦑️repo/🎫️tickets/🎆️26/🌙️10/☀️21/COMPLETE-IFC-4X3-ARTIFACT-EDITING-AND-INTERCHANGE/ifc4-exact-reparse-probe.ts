import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { createHash } from "node:crypto";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any");
const { parsePart21 } = await import(resolve("✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/📐️part21/🟦️.ts"));
const { decodeIfc4 } = await import(resolve(root, "🚪️io/🟦️.ts"));
const text = await readFile(resolve(root, "🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc"), "utf8");
console.log(JSON.stringify({sha256:createHash("sha256").update(text).digest("hex"),bytes:Buffer.byteLength(text)}));
for(let run=0;run<5;run++){
 let start=performance.now(); const model=decodeIfc4(text); const decoded=performance.now()-start;
 start=performance.now(); const document=parsePart21(text); const reparsed=performance.now()-start;
 const p=document.instances.find(e=>e.id===16978n)!, o=document.instances.find(e=>e.id===16982n)!;
 console.log(JSON.stringify({run,decoded,reparsed,entities:model.entities.length,records:document.instances.length,point:p.entities[0]?.args[0],scale:o.entities[0]?.args[3]}));
}
