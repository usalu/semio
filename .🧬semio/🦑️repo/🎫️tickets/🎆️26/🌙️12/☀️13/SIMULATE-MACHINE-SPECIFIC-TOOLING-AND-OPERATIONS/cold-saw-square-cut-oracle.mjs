import {Box3,BoxGeometry,Vector2,Vector3} from 'three';
import {readFileSync} from 'node:fs';
const f=JSON.parse(readFileSync(new URL('./cold-saw-square-cut.json',import.meta.url),'utf8'));
const near=(a,b)=>Math.abs(a-b)<1e-9, box=(a,b)=>new Box3(new Vector3(...a),new Vector3(...b));
function meshVolume(bounds){const d=box(...bounds).getSize(new Vector3()),g=new BoxGeometry(d.x,d.y,d.z).toNonIndexed(),p=g.getAttribute('position');let v=0;for(let i=0;i<p.count;i+=3){const a=new Vector3().fromBufferAttribute(p,i),b=new Vector3().fromBufferAttribute(p,i+1),c=new Vector3().fromBufferAttribute(p,i+2);v+=a.dot(b.cross(c))/6}g.dispose();return Math.abs(v)}
function plan(row){const s={...f.stock,...row.stock},m={...f.machine,...row.machine},c={...f.cut,...row.cut},[lo,hi]=[s.min,s.max];
 const scalar=[...lo,...hi,...m.pivot,...m.pivotSize,...m.slotX,...Object.entries(m).filter(([k,v])=>!['pivot','pivotSize','slotX'].includes(k)).map(([,v])=>v),...Object.values(c)];
 if(s.material!=='mildSteel'||s.shape!=='certifiedAlignedBox'||!scalar.every(Number.isFinite))return null;
 if([m.bladeRadius,m.kerf,m.armLength,m.spindleRadius,m.spindleWidth,m.guardWidth,m.guardHeight,m.armWidth,...m.pivotSize,m.maxWidth,m.maxHeight,m.minClampLength,m.minOffcutLength,m.viseClearance,m.jawThickness,m.slotWidth,m.slotClearance].some(v=>v<=0)||(lo.some((v,i)=>v>=hi[i]))||m.spindleRadius>=m.bladeRadius||hi[0]-lo[0]>m.maxWidth||hi[2]-lo[2]>m.maxHeight||c.miterAngle!==0||c.startAngle < -Math.PI/2||c.endAngle>0||c.startAngle>=c.endAngle)return null;
 const left=c.station-m.kerf/2,right=c.station+m.kerf/2;if(left<=lo[1]||right>=hi[1]||c.clampTo-lo[1]<m.minClampLength||c.clampTo>left-m.viseClearance||hi[1]-right<m.minOffcutLength)return null;
 const center=angle=>new Vector2(m.pivot[0]+m.armLength*Math.sin(angle),m.pivot[1]-m.armLength*Math.cos(angle)),start=center(c.startAngle),end=center(c.endAngle),clamp=(n,a,b)=>Math.min(b,Math.max(a,n));
 if(start.distanceTo(new Vector2(clamp(start.x,lo[0],hi[0]),clamp(start.y,lo[2],hi[2])))<=m.bladeRadius)return null;
 if([[lo[0],lo[2]],[lo[0],hi[2]],[hi[0],lo[2]],[hi[0],hi[2]]].some(([x,z])=>end.distanceTo(new Vector2(x,z))>=m.bladeRadius))return null;
 const x0=start.x,x1=end.x,z0=end.y,z1=start.y,r=m.bladeRadius,y=c.station;
 const wheel=box([x0-r,y-m.kerf/2,z0-r],[x1+r,y+m.kerf/2,z1+r]);
 if(m.slotX[0]>x0-r||m.slotX[1]<x1+r||m.slotY-m.slotWidth/2>y-m.kerf/2-m.slotClearance||m.slotY+m.slotWidth/2<y+m.kerf/2+m.slotClearance)return null;
 const spindle=box([x0-m.spindleRadius,y-m.spindleWidth/2,z0-m.spindleRadius],[x1+m.spindleRadius,y+m.spindleWidth/2,z1+m.spindleRadius]);
 const guard=box([x0-r,y-m.guardWidth/2,z0],[x1+r,y+m.guardWidth/2,z1+r+m.guardHeight]);
 const arm=box([x0-m.armWidth/2,y-m.armWidth/2,z0-m.armWidth/2],[m.pivot[0]+m.armWidth/2,y+m.armWidth/2,m.pivot[1]]);
 const pivot=box([m.pivot[0]-m.pivotSize[0]/2,y-m.pivotSize[1]/2,m.pivot[1]-m.pivotSize[2]/2],[m.pivot[0]+m.pivotSize[0]/2,y+m.pivotSize[1]/2,m.pivot[1]+m.pivotSize[2]/2]);
 const jaws=[box([lo[0]-m.jawThickness,lo[1],lo[2]],[lo[0],c.clampTo,hi[2]]),box([hi[0],lo[1],lo[2]],[hi[0]+m.jawThickness,c.clampTo,hi[2]])];const stock=box(lo,hi);
 if([spindle,guard,arm,pivot].some(part=>part.intersectsBox(stock))||jaws.some(jaw=>wheel.intersectsBox(jaw)))return null;
 if(row.obstacle){const obstacle=box(row.obstacle.min,row.obstacle.max),groups={blade:[wheel],spindle:[spindle],guard:[guard],arm:[arm],pivot:[pivot],jaw:jaws},hits=Object.entries(groups).filter(([,parts])=>parts.some(part=>part.intersectsBox(obstacle))).map(([name])=>name);if(hits.length!==1||hits[0]!==row.id.split('-')[0])throw Error(row.id+': non-isolated collision '+hits);return null;}
 return {pieces:[[lo,[hi[0],left,hi[2]]],[[lo[0],right,lo[2]],hi]],start:[start.x,start.y],end:[end.x,end.y]};}
for(const c of f.cases){const p=plan(c);if(Boolean(p)!==c.accept)throw Error(c.id+': admission mismatch');if(!p)continue;const volumes=p.pieces.map(meshVolume),total=meshVolume([f.stock.min,f.stock.max]);for(let i=0;i<2;i++){if(!near(volumes[i],f.expected.volumes[i]))throw Error('volume');for(let j=0;j<2;j++)for(let k=0;k<3;k++)if(!near(p.pieces[i][j][k],f.expected.pieces[i][j][k]))throw Error('bounds');}if(!near(total-volumes[0]-volumes[1],f.expected.removed))throw Error('kerf');console.log(JSON.stringify({id:c.id,volumes,removed:total-volumes[0]-volumes[1],start:p.start,end:p.end}));}console.log(JSON.stringify({cases:f.cases.length,accepted:f.cases.filter(c=>c.accept).length}));
