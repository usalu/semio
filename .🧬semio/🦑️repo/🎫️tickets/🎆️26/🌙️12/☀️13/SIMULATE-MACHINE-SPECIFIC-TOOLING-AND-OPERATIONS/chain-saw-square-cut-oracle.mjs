import {Box3,BoxGeometry,Vector3} from "three";
import {readFileSync} from "node:fs";
const fixture=JSON.parse(readFileSync(new URL("./chain-saw-square-cut.json",import.meta.url),"utf8"));
const near=(a,b)=>Math.abs(a-b)<1e-9;
const box=(min,max)=>new Box3(new Vector3(...min),new Vector3(...max));
function meshVolume(bounds){const d=box(...bounds).getSize(new Vector3()),g=new BoxGeometry(d.x,d.y,d.z).toNonIndexed(),p=g.getAttribute("position");let v=0;for(let i=0;i<p.count;i+=3){const a=new Vector3().fromBufferAttribute(p,i),b=new Vector3().fromBufferAttribute(p,i+1),c=new Vector3().fromBufferAttribute(p,i+2);v+=a.dot(b.cross(c))/6}g.dispose();return Math.abs(v)}
function evaluate(c){
 const {min,max}=c.stock,t=c.tool,{start,end}=c.feed,y=c.station,[x0,y0,z0]=min,[x1,y1,z1]=max;
 if((c.family==="timber"&&c.material!=="timber")||(c.family==="diamond"&&c.material!=="concrete"))return null;
 if(![...min,...max,...Object.values(t).filter(x=>typeof x==="number"),...t.housing,...t.handle,start,end,y].every(Number.isFinite)||Object.values(t).filter(x=>typeof x==="number").some(x=>x<=0)||x1<=x0||y1<=y0||z1<=z0||t.noseRadius*2!==t.barWidth||z1-z0>t.maxCutDepth||z1-z0+t.upperClearance+t.lowerClearance+2*t.noseRadius>t.barLength||start>x0-t.barWidth/2+1e-9||end<x1+t.barWidth/2-1e-9||start<x0-t.barWidth-1e-9||end>x1+t.barWidth+1e-9||y-t.kerf/2<=y0||y+t.kerf/2>=y1)return null;
 const half=t.barWidth/2, top=z1+t.upperClearance, bottom=top-t.barLength, noseZ=bottom+t.noseRadius;
 const loop=box([start-half,y-t.kerf/2,bottom],[end+half,y+t.kerf/2,top]);
 const nose=box([start-t.noseRadius,y-t.kerf/2,noseZ-t.noseRadius],[end+t.noseRadius,y+t.kerf/2,noseZ+t.noseRadius]);
 const housing=box([start-t.housing[0]/2,y-t.housing[1]/2,top],[end+t.housing[0]/2,y+t.housing[1]/2,top+t.housing[2]]);
 const handle=box([start-t.handle[0]/2,y+t.housing[1]/2,top],[end+t.handle[0]/2,y+t.housing[1]/2+t.handle[1],top+t.handle[2]]);
 if(c.obstacle&&[loop,nose,housing,handle].some(b=>b.intersectsBox(box(c.obstacle.min,c.obstacle.max))))return null;
 return {pieces:[[min,[x1,y-t.kerf/2,z1]],[[x0,y+t.kerf/2,z0],max]],envelope:{loop,nose,housing,handle}};
}
for(const row of fixture.cases){const base=row.base?fixture.cases.find(x=>x.id===row.base):row,c={...base,...row,tool:{...base.tool,...row.tool},feed:{...base.feed,...row.feed}},result=evaluate(c);if(Boolean(result)!==row.accept)throw Error(row.id+": admission mismatch");if(!result)continue;const volumes=result.pieces.map(meshVolume),total=meshVolume([c.stock.min,c.stock.max]),removed=total-volumes[0]-volumes[1];if(!volumes.every((x,i)=>near(x,c.expected.volumes[i]))||!near(removed,c.expected.removed))throw Error(row.id+": mesh volume mismatch");console.log(JSON.stringify({id:row.id,volumes,removed}));}
console.log(JSON.stringify({cases:fixture.cases.length,accepted:fixture.cases.filter(c=>c.accept).length}));
