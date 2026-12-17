import assert from "node:assert/strict";
import {Box3,BoxGeometry,CircleGeometry,Vector3} from "three";
const cases=await Bun.file(import.meta.dir+"/dado-contract.json").json();
const [min,max]=cases.stock;
const material=cases.material;
const spindleZ=min[2]+cases.tool.exposure-cases.tool.radius;
const circle=new CircleGeometry(cases.tool.radius,16384).translate(0,spindleZ,0);
const p=circle.getAttribute("position");
let projection=0;
for(let i=1;i<p.count;i++){
  const j=i===p.count-1?1:i+1;
  const [x0,z0,x1,z1]=[p.getX(i),p.getY(i),p.getX(j),p.getY(j)];
  if((z0-min[2])*(z1-min[2])>0 || z0===z1)continue;
  const position=x0+(x1-x0)*(min[2]-z0)/(z1-z0);
  projection=Math.max(projection,Math.abs(position));
}
const groove=new BoxGeometry(max[0]-min[0],cases.tool.width,cases.tool.exposure);
const size=new Box3().setFromBufferAttribute(groove.getAttribute("position")).getSize(new Vector3());
const accepted=cases.tests.filter(row=>{
  const [x0,x1]=row.feed, y=row.fence;
  return row.material===material && x0<=min[0]-projection && x1>=max[0]+projection
    && x1-x0<=cases.tool.travel && y-cases.tool.width/2>min[1] && y+cases.tool.width/2<max[1]
    && cases.tool.exposure+cases.tool.remainingWeb<=max[2]-min[2];
}).map(row=>row.id);
assert.deepEqual(accepted,cases.expected.accepted);
assert(Math.abs(projection-cases.expected.bottomHalfChord)<1e-7);
assert(Math.abs(size.x*size.y*size.z-cases.expected.removedVolume)<1e-10);
console.log("Three.js confirms full-feed underside groove, circular approach and retained web");
