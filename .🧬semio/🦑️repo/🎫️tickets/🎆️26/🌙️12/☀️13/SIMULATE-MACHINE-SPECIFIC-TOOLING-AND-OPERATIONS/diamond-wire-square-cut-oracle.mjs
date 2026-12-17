import {Box3,BoxGeometry,Vector3} from "three";
import {readFileSync} from "node:fs";
const f=JSON.parse(readFileSync(new URL("./diamond-wire-square-cut.json",import.meta.url),"utf8"));
const near=(a,b)=>Math.abs(a-b)<1e-8,box=(a,b)=>new Box3(new Vector3(...a),new Vector3(...b));
function volume(bounds){const d=box(...bounds).getSize(new Vector3()),g=new BoxGeometry(d.x,d.y,d.z).toNonIndexed(),p=g.getAttribute("position");let v=0;for(let i=0;i<p.count;i+=3){const a=new Vector3().fromBufferAttribute(p,i),b=new Vector3().fromBufferAttribute(p,i+1),c=new Vector3().fromBufferAttribute(p,i+2);v+=a.dot(b.cross(c))/6}g.dispose();return Math.abs(v)}
function plan(c){
 const stock={...f.stock,...c.stock},r={...f.rig,...c.rig},[mn,mx]=[stock.min,stock.max],[x0,y0,z0]=mn,[x1,y1,z1]=mx,h=r.wireDiameter/2,[g0,g1]=r.guideY,p=r.guidePitchRadius,d=r.drivePitchRadius,dy=g0-p+d;
 const lengths=[r.wireDiameter,r.wireSpan,r.maxSection,p,d,r.guideWidth,r.driveWidth,r.sideClearance,r.railHalfWidth,...r.driveHousing];
 if(stock.shape!=="certifiedAlignedBox"||stock.material!=="concrete"||![...mn,...mx,...Object.values(r).flat()].every(Number.isFinite)||lengths.some(v=>v<=0)||x1<=x0||y1<=y0||z1<=z0||p<=h||d<=h||r.guideWidth<r.wireDiameter||r.driveWidth<r.wireDiameter||g1<=g0||g1-g0>r.wireSpan||g0+p+h>y0-r.sideClearance||g1-p-h<y1+r.sideClearance||r.returnX-r.station<=p+Math.max(p,d)+1e-6||g1-dy<=1e-6||Math.max(x1-x0,y1-y0,z1-z0)>r.maxSection||r.approachZ<z1+h||r.finishZ>z0-h||r.station-h<=x0+1e-6||r.station+h>=x1-1e-6)return null;
 const lo=r.finishZ,hi=r.approachZ,s=r.station,t=r.returnX;
 const cut=box([s-h,g0-h,lo-h],[s+h,g1+h,hi+h]);
 const ret=box([t-h,dy-h,lo-h],[t+h,g1+h,hi+h]);
 const connectors=[box([s+p-h,g0-p-h,lo-h],[t-d+h,g0-p+h,hi+h]),box([s+p-h,g1+p-h,lo-h],[t-p+h,g1+p+h,hi+h])];
 const defs=[[s+p,g0,p,r.guideWidth],[s+p,g1,p,r.guideWidth],[t-p,g1,p,r.guideWidth],[t-d,dy,d,r.driveWidth]];
 const wheels=defs.map(([x,y,a,z])=>box([x-a-h,y-a-h,lo-z/2],[x+a+h,y+a+h,hi+z/2]));
 const railY=[g0-p-r.railHalfWidth,g1+p+r.railHalfWidth],rails=railY.map(y=>box([s+p-r.railHalfWidth,y-r.railHalfWidth,lo-r.guideWidth/2],[s+p+r.railHalfWidth,y+r.railHalfWidth,hi+r.guideWidth/2]));
 const returnRails=[[g1,r.guideWidth],[dy,r.driveWidth]].map(([y,width])=>box([t+h,y-r.railHalfWidth,lo-width/2],[t+h+2*r.railHalfWidth,y+r.railHalfWidth,hi+width/2]));
 const [hx,hy,hz]=r.driveHousing,motor=box([t-d-hx/2,dy-hy/2,lo+r.driveWidth/2],[t-d+hx/2,dy+hy/2,hi+r.driveWidth/2+hz]);
 if([ret,...connectors,...wheels,motor,...rails,...returnRails].some(b=>b.intersectsBox(box(mn,mx))))return null;
 if(c.obstacle){
  const o=box(c.obstacle.min,c.obstacle.max),groups={cut:[cut],guide:wheels.slice(0,3),return:[ret],connector0:[connectors[0]],connector1:[connectors[1]],drive:[wheels[3]],rail:rails,returnrail:returnRails,motor:[motor]};
  const hits=Object.entries(groups).filter(([,v])=>v.some(b=>b.intersectsBox(o))).map(([k])=>k),expected=c.id.split("-")[0];
  if(hits.length!==1||hits[0]!==expected)throw Error(c.id+": non-isolated collision "+hits);if(hits.length)return null;
 }
 return [[mn,[s-h,y1,z1]],[[s+h,y0,z0],mx]];
}
for(const c of f.cases){const pieces=plan(c);if(Boolean(pieces)!==c.accept)throw Error(c.id+": admission mismatch");if(!pieces)continue;const values=pieces.map(volume),removed=volume([f.stock.min,f.stock.max])-values[0]-values[1];for(let i=0;i<2;i++)if(!near(values[i],f.expected.volumes[i]))throw Error("volume");if(!near(removed,f.expected.removed))throw Error("kerf");console.log(JSON.stringify({id:c.id,values,removed}));}
console.log(JSON.stringify({cases:f.cases.length,accepted:f.cases.filter(c=>c.accept).length}));
