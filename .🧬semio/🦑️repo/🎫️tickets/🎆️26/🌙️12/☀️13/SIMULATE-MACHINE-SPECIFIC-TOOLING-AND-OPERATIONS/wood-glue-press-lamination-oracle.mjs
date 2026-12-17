import assert from 'node:assert/strict';import {Box3,Vector2,Vector3,ShapeUtils} from 'three';
const f=await Bun.file(new URL('./wood-glue-press-lamination.json',import.meta.url)).json(),near=(a,b)=>Math.abs(a-b)<=1e-9,asBox=(b,d)=>new Box3(...b.map(p=>new Vector3(...p).add(d))),positive=b=>['x','y','z'].every(k=>Number.isFinite(b.min[k])&&Number.isFinite(b.max[k])&&b.max[k]>b.min[k]),hit=(a,b)=>{return a.intersectsBox(b)};
function evaluate(row){
 const d=new Vector3(...(row.shift??[0,0,0])),m={...f.machine,...row.machine},p=[{...f.panels[0],...row.panel0},{...f.panels[1],...row.panel1}],a=asBox(p[0].bounds,d),b=asBox(p[1].bounds,d),lower=asBox(row.lowerPlaten??f.lowerPlaten,d),occupied=(row.occupied??[]).map(x=>asBox(x,d));
 if(!Object.values(m).every(v=>Number.isFinite(v)&&v>0)||![a,b,lower,...occupied].every(positive)||m.glueLine<0.00005||m.glueLine>0.0005)return {result:'Invalid'};
 if(!p[0].id||!p[1].id||p[0].id===p[1].id)return {result:'Identity'};
 if(p.some(v=>v.material!=='Timber'||!v.certified))return {result:'Material'};
 const adhesive={...f.adhesive,...row.adhesive};if(adhesive.kind!=='WoodGlue'||!adhesive.spreadConfirmed)return {result:'Adhesive'};
 if(p.some(v=>!v.aligned)||!['x','y'].every(k=>near(a.min[k],b.min[k])&&near(a.max[k],b.max[k])))return {result:'Alignment'};
 if(!near(b.min.z-a.max.z,m.glueLine))return {result:'GlueLine'};
 const size=a.getSize(new Vector3()),ls=lower.getSize(new Vector3());if(!near(size.x,m.glueWidth)||!near(size.y,m.glueDepth)||size.x>m.platenWidth||size.y>m.platenDepth||!near(lower.max.z,a.min.z)||!near(ls.z,m.platenThickness)||!near(ls.x,m.platenWidth)||!near(ls.y,m.platenDepth)||!['x','y'].every(k=>lower.min[k]<=a.min[k]&&lower.max[k]>=a.max[k]))return {result:'Platen'};
 const open=lower.max.z+m.daylight,stroke=open-b.max.z;if(!Number.isFinite(stroke)||stroke<=0||stroke>m.maximumStroke)return {result:'Stroke'};
 if(!(m.rodRadius<m.glandInnerRadius&&m.glandInnerRadius<m.glandOuterRadius)||lower.max.z+m.glandBase<=open+m.platenThickness)return {result:'Gland'};
 if(m.openTime<60||m.openTime>900||m.clampTime<900||m.clampTime>86400)return {result:'Timing'};
 const center=lower.getCenter(new Vector3()),platenSweep=new Box3(new Vector3(lower.min.x,lower.min.y,b.max.z),new Vector3(lower.max.x,lower.max.y,open+m.platenThickness)),rod=new Box3(new Vector3(center.x-m.rodRadius,center.y-m.rodRadius,b.max.z+m.platenThickness),new Vector3(center.x+m.rodRadius,center.y+m.rodRadius,lower.max.z+m.glandBase+m.glandHeight)),gland=new Box3(new Vector3(center.x-m.glandOuterRadius,center.y-m.glandOuterRadius,lower.max.z+m.glandBase),new Vector3(center.x+m.glandOuterRadius,center.y+m.glandOuterRadius,lower.max.z+m.glandBase+m.glandHeight)),glue=new Box3(new Vector3(a.min.x,a.min.y,a.max.z),new Vector3(a.max.x,a.max.y,b.min.z));
 if(![platenSweep,rod,gland,glue].every(positive))return {result:'Invalid'};
 if(occupied.some(o=>[a,b,lower,platenSweep,rod,gland,glue].some(x=>hit(o,x))))return {result:'Obstruction'};
 const area=Math.abs(ShapeUtils.area([new Vector2(0,0),new Vector2(size.x,0),new Vector2(size.x,size.y),new Vector2(0,size.y)]));return {result:'Ok',area,adhesiveVolume:area*m.glueLine,stroke};
}
for(const row of f.cases){const got=evaluate(row);assert.equal(got.result,row.expect,row.id);for(const [k,v]of Object.entries(row.reference??{}))assert(near(got[k],v),row.id+' '+k+' '+got[k]);}console.log('Glue Press: '+f.cases.length+' independent Three.js cases passed.');
