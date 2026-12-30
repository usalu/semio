import { readFile } from "node:fs/promises";
import { Vector3 } from "three";
const data=JSON.parse(await readFile(new URL("./🔣️step-bound-orientation.json",import.meta.url),"utf8"));
for(const c of data.cases){
 const points=c.expected.map(([i,forward]:[number,boolean])=>new Vector3(...data.vertices[data.edges[i][forward?0:1]]));
 const end=c.expected.map(([i,forward]:[number,boolean])=>new Vector3(...data.vertices[data.edges[i][forward?1:0]]));
 for(let i=0;i<points.length;i++)if(!end[i].equals(points[(i+1)%points.length]))throw Error("loop is not closed");
 const normal=points[1].clone().sub(points[0]).cross(points[2].clone().sub(points[0]));
 if(normal.z!==c.normalZ)throw Error("wrong bound orientation");
}
console.log("PASS Three.js closed-loop and winding oracle");
