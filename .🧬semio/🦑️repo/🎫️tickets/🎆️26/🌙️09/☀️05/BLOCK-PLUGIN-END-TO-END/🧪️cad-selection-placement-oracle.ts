import { readFile } from "node:fs/promises";
import { Matrix4, Quaternion, Vector3 } from "three";
const cases=JSON.parse(await readFile(new URL("./🔣️cad-brep-selection.json",import.meta.url),"utf8"));
for(const c of cases.filter((x:any)=>x.transform)){
 const t=c.transform; const matrix=new Matrix4().compose(new Vector3(...t.translation),new Quaternion(...t.rotation),new Vector3(...t.scale));
 const admissible=matrix.equals(new Matrix4())&&!c.hasSpatialParent;
 if(admissible!==(c.outcome==="brep-1"))throw Error(`placement oracle: ${c.id}`);
}
console.log("PASS: Three.js confirms fixture placement identity/refusals");
