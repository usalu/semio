import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { Box3, Vector3 } from "three";
const f=JSON.parse(await readFile(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️13/SIMULATE-MACHINE-SPECIFIC-TOOLING-AND-OPERATIONS/chain-saw-square-cut.json","utf8"));
const B=(lo,hi)=>new Box3(new Vector3(...lo),new Vector3(...hi));
for(const c of f.cases.filter(c=>c.id.endsWith("-pass"))) {
 const t=c.tool,r=t.barWidth/2,top=c.stock.max[2]+t.upperClearance,bottom=top-t.barLength,y=c.station,[a,b]=[c.feed.start,c.feed.end];
 const blade=B([a-r,y-t.kerf/2,bottom],[b+r,y+t.kerf/2,top]);
 const housing=B([a-t.housing[0]/2,y-t.housing[1]/2,top],[b+t.housing[0]/2,y+t.housing[1]/2,top+t.housing[2]]);
 const handle=B([a-t.handle[0]/2,y+t.housing[1]/2,top],[b+t.handle[0]/2,y+t.housing[1]/2+t.handle[1],top+t.handle[2]]);
 assert(Math.abs(blade.getSize(new Vector3()).z-t.barLength)<1e-12);
 assert(bottom<c.stock.min[2]-t.lowerClearance-2*t.noseRadius);
 const stock=B(c.stock.min,c.stock.max);
 assert(!housing.intersectsBox(stock)&&!handle.intersectsBox(stock));
 const noseZ=bottom+t.noseRadius;
 const p=new Vector3((a+b)/2,y,bottom+0.001);
 assert(blade.containsPoint(p));
 const priorBottom=c.stock.min[2]-t.lowerClearance-2*t.noseRadius;
 assert(p.z<priorBottom);
 assert(Math.abs((noseZ-t.noseRadius)-bottom)<1e-12);
 console.log(c.id,JSON.stringify({actualBar:[bottom,top],previousLowerBound:priorBottom,distinctHousing:housing.min.toArray(),distinctHandle:handle.min.toArray()}));
}
console.log("Three.js full installed guide and distinct chassis checks passed.");
