import { readFile } from "node:fs/promises";
import { Box3, CylinderGeometry, Vector3 } from "three";
const { lower, upper, tool, expected } = JSON.parse(await readFile("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/spot-weld-contact.json", "utf8"));
if (tool.throatApproach !== "negativeX") throw Error("unsupported throat approach");
const v = a => new Vector3(...a), box = s => new Box3(v(s.min), v(s.max));
const intersection = box(lower).intersect(box(upper));
const eq = (a,b,tol=1e-12) => { if (Math.abs(a-b)>tol) throw Error(`reference mismatch: ${a} vs ${b}`); };
for (let i=0;i<2;i++) { eq(intersection.min.getComponent(i),expected.overlapMin[i]); eq(intersection.max.getComponent(i),expected.overlapMax[i]); }
eq(intersection.min.z,0); eq(intersection.max.z,0);
eq(upper.max[2]-lower.min[2], expected.stack);
eq(tool.entry[0]-Math.min(lower.min[0],upper.min[0]),expected.throat);
eq(-tool.lowerPenetration,expected.nuggetBottom); eq(tool.upperPenetration,expected.nuggetTop);
const height=tool.lowerPenetration+tool.upperPenetration, mesh=new CylinderGeometry(tool.nuggetRadius,tool.nuggetRadius,height,4096);
const p=mesh.attributes.position, ix=mesh.index; let volume=0;
for(let i=0;i<ix.count;i+=3){const a=new Vector3().fromBufferAttribute(p,ix.getX(i)), b=new Vector3().fromBufferAttribute(p,ix.getX(i+1)), c=new Vector3().fromBufferAttribute(p,ix.getX(i+2));volume+=a.dot(b.cross(c))/6;}
mesh.dispose(); eq(Math.abs(volume)/height,expected.supportArea,expected.supportArea*1e-5);
console.log("Three.js independently confirms common contact, electrode stack and nugget cross-section");
