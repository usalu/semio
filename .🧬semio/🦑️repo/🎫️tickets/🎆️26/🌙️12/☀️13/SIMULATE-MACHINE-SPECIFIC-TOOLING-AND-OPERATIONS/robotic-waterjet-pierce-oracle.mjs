import assert from "node:assert/strict";
import {Box3,CylinderGeometry,Triangle,Vector3} from "three";
const corpus=await Bun.file(new URL("./robotic-waterjet-pierce.json",import.meta.url)).json();
const v=a=>new Vector3(...a);
const make=(b,delta)=>new Box3(...b.map(v)).translate(delta);
const eps=1e-10;
const near=(a,b)=>Math.abs(a-b)<=eps;
const positive=xs=>xs.every(x=>Number.isFinite(x)&&x>0);
const pad=b=>b.clone().expandByScalar(eps);
function meshVolume(r,s,height){
    const geometry=new CylinderGeometry(r,s,height,4096);
    const positions=geometry.getAttribute("position"),index=geometry.index;
    const tri=new Triangle(),normal=new Vector3(),cross=new Vector3();
    let integral=0;
    for(let i=0;i<index.count;i+=3){
        tri.a.fromBufferAttribute(positions,index.getX(i));
        tri.b.fromBufferAttribute(positions,index.getX(i+1));
        tri.c.fromBufferAttribute(positions,index.getX(i+2));
        if(tri.getNormal(normal).lengthSq())integral+=tri.a.dot(cross.crossVectors(tri.b,tri.c));
    }
    geometry.dispose();
    return Math.abs(integral/6);
}
function oracle(row){
    const d=v(row.shift??[0,0,0]),stock=make(row.stock??corpus.stock,d);
    const datum=v(row.datum??corpus.datum).add(d),axis=v(row.axis??corpus.axis);
    const n={...corpus.nozzle,...row.nozzle},w={...corpus.setup,...row.setup};
    const [bed,catcher,left,right]=["bed","catcher","leftSupport","rightSupport"].map(k=>make(w[k],d));
    const occupied=(row.occupied??[]).map(b=>make(b,d)),water=w.waterLevel+d.z;
    if((row.material??corpus.material)!=="MildSteel")return {status:"Material"};
    if(![stock,bed,catcher,left,right,...occupied].every(b=>positive(b.getSize(new Vector3()).toArray())&&!b.isEmpty()))return {status:"Invalid"};
    if(!axis.equals(v([0,0,-1])))return {status:"Axis"};
    const {x,y,z}=datum,{min,max}=stock,size=stock.getSize(new Vector3());
    if(!near(z,max.z))return {status:"Datum"};
    const values=["ratedThickness","entryRadius","exitRadius","nozzleDiameter","standoff","maxStandoff","approach","bodyRadius","bodyHeight","bedWidth","bedDepth","catchClearance","minWaterDepth"];
    if(!positive(values.map(k=>n[k]))||n.exitRadius<n.nozzleDiameter||n.entryRadius<n.exitRadius||n.standoff>n.maxStandoff||n.bodyRadius<=n.entryRadius||n.catchClearance<=n.entryRadius)return {status:"Tool"};
    if(size.z>n.ratedThickness+eps)return {status:"Depth"};
    if(!new Box3(v([min.x+n.entryRadius+eps,min.y+n.entryRadius+eps,min.z]),v([max.x-n.entryRadius-eps,max.y-n.entryRadius-eps,max.z])).containsPoint(datum))return {status:"Edge"};
    if(!positive([n.primePressure,n.piercePressure,n.maxPressure])||n.primePressure>=n.piercePressure||n.piercePressure>n.maxPressure)return {status:"Pressure"};
    if(!positive([n.primeSeconds,n.pierceSeconds,n.breakthroughRate,n.maxStationarySeconds])||n.pierceSeconds<(size.z-eps)/n.breakthroughRate||n.primeSeconds+n.pierceSeconds>n.maxStationarySeconds)return {status:"Time"};
    if(!(w.caught&&w.abrasiveReady&&w.breakthroughObserved))return {status:"Setup"};
    const column=(r,lo,hi)=>new Box3(v([x-r,y-r,lo]),v([x+r,y+r,hi]));
    const out=column(n.catchClearance,water,min.z);
    const air=column(n.bodyRadius,max.z+n.standoff,max.z+n.standoff+n.approach+n.bodyHeight);
    if(water>=min.z||catcher.max.z>min.z||water>catcher.max.z||water-catcher.min.z+eps<n.minWaterDepth
        ||!pad(catcher).containsBox(column(n.catchClearance,water,catcher.max.z)))return {status:"Catch"};
    const patch=b=>Math.min(max.x,b.max.x)-Math.max(min.x,b.min.x);
    if([left,right].some(b=>!near(b.max.z,min.z)||b.min.y>min.y+eps||b.max.y+eps<max.y||patch(b)+eps<size.x*.15)
        ||left.max.x>=right.min.x||left.intersectsBox(out)||right.intersectsBox(out))return {status:"Support"};
    const travel=bed.getSize(new Vector3());
    if(travel.x>n.bedWidth+eps||travel.y>n.bedDepth+eps||![stock,air,catcher,left,right].every(b=>pad(bed).containsBox(b)))return {status:"Bed"};
    if(occupied.some(b=>air.intersectsBox(b)||out.intersectsBox(b)))return {status:"Obstruction"};
    return {status:"Ok",volume:meshVolume(n.entryRadius,n.exitRadius,size.z)};
}
for(const row of corpus.cases){
    const observed=oracle(row);
    assert.equal(observed.status,row.expect,row.id);
    if(row.reference)assert.ok(Math.abs(observed.volume-row.reference.volume)<1e-12,row.id+": "+observed.volume);
}
console.log("Three.js pierce admission and independent closed mesh volume passed "+corpus.cases.length+" rows");
