import { readFile } from "node:fs/promises";
import { Box3, Vector3 } from "three";
const f=JSON.parse(await readFile("🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✅validation/🧪️tests/🧫️cases/self-intersection-broadphase.json","utf8"));
const boxes=f.boxes.map(b=>new Box3(new Vector3(...b.min),new Vector3(...b.max)));
const pairs=[];
for(let i=0;i<boxes.length;i++)for(let j=i+1;j<boxes.length;j++)if(boxes[i].intersectsBox(boxes[j]))pairs.push([f.boxes[i].id,f.boxes[j].id]);
if(JSON.stringify(pairs)!==JSON.stringify(f.expectedPairs))throw Error(`Three.js overlap mismatch ${JSON.stringify(pairs)}`);
console.log("Three.js confirms all candidate pairs, including exact face and point touches");
