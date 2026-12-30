import {createRequire} from "node:module";
import {resolve,dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {readFileSync} from "node:fs";
const ticket=dirname(fileURLToPath(import.meta.url)), repo=resolve(ticket,"../../../../../../..");
const require=createRequire(join(repo,"package.json"));
const {Vector3,Matrix4}=await import(require.resolve("three"));
const f=join(repo,"✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🏭️reconstruction/🧪️tests/🔬️unit/🧷️capture-priors-run/📍️alignment.json");
const fixture=JSON.parse(readFileSync(f,"utf8"));
for(const test of fixture.cases){
 const from=test.source.map(v=>new Vector3(...v)),to=test.target.map(v=>new Vector3(...v));
 if(test.accepted) {
  const matrix=test.id==="three-similarity"?new Matrix4().makeRotationZ(Math.PI/2).scale(new Vector3(2,2,2)).setPosition(1,2,0):new Matrix4().makeTranslation(0.125,0,0);
  const max=Math.max(...from.map((p,i)=>p.clone().applyMatrix4(matrix).distanceTo(to[i])));
  if(max>fixture.tolerance)throw Error(test.id+" residual "+max);
  console.log(test.id,"accepted residual",max);
 }else{
  const a=from[0].distanceTo(from[1]), b=from[0].distanceTo(from[2]), x=to[0].distanceTo(to[1]), y=to[0].distanceTo(to[2]);
  const lower=Math.abs(x/a-y/b)*Math.min(a,b)/4;
  if(lower<=fixture.tolerance)throw Error(test.id+" not proven incompatible");
  console.log(test.id,"incompatible residual lower bound",lower);
 }
}
