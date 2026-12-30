import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { binary64Value } from "@semio-tech/framework/value/ieee754";
const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any");
const { decodeIfc4 } = await import(resolve(root, "🚪️io/🟦️.ts"));
const original = await readFile(resolve(root, "🧪️tests/🧫️fixtures/🏢️nakagin-capsule-tower/🏢️nakagin-capsule-tower.ifc"), "utf8");
const point = "#16978=IFCCARTESIANPOINT((0.,0.,0.));", op = "#16982=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#16979,#16980,#16978,1.,#16981);";
if (original.split(point).length !== 2 || original.split(op).length !== 2) throw Error("fixture changed");
for (const [label,text] of [["source",original],["tiny",original.replace(point, point.replace("0.,0.,0.","1.E-400,0.,0."))],["near-one",original.replace(op,op.replace(",1.,",",1.00000000000000001,"))]] as const) {
 const model=decodeIfc4(text), p=model.entities.find(e=>e.id===16978n)!, o=model.entities.find(e=>e.id===16982n)!;
 const list=p.args[0]; if(list?.kind!=="aggregate" || list.value[0]?.kind!=="real" || o.args[3]?.kind!=="real")throw Error("unexpected values");
 console.log(JSON.stringify({label,point:binary64Value(list.value[0].value),scale:binary64Value(o.args[3].value),pointBits:list.value[0].value.bits.toString(16),scaleBits:o.args[3].value.bits.toString(16)}));
}
