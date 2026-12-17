import assert from "node:assert/strict";
import {Box3,CylinderGeometry,Vector3} from "three";
import {join} from "node:path";
const fixture=await Bun.file(join(import.meta.dir,"forstner-press-contract.json")).json();
const vector=point=>new Vector3(...point);
const box=([lo,hi])=>new Box3(vector(lo),vector(hi));
const hasVolume=b=>b.getSize(new Vector3()).toArray().every(n=>Number.isFinite(n)&&n>0);
const trapezoid=(radius,topRadius,height)=>{
    const shape=new CylinderGeometry(topRadius,radius,height,4096,1,false);
    const points=shape.attributes.position;
    const a=new Vector3(),b=new Vector3(),c=new Vector3();
    const ids=shape.getIndex();
    let sum=0;
    for(let i=0;i<ids.count;i+=3){
        a.fromBufferAttribute(points,ids.getX(i));
        b.fromBufferAttribute(points,ids.getX(i+1));
        c.fromBufferAttribute(points,ids.getX(i+2));
        sum+=a.dot(b.cross(c))/6;
    }
    shape.dispose();
    return Math.abs(sum);
};
function inspect(row){
    const shift=vector(row.shift??[0,0,0]),stock=box(row.dimensions??fixture.stock).translate(shift);
    const point=vector(row.datum??fixture.datum).add(shift);
    const fixtures=(row.obstacles??[]).map(bounds=>box(bounds).translate(shift));
    const s={...fixture.settings,...row.settings};
    if(!hasVolume(stock)||fixtures.some(b=>!hasVolume(b))||!(s.spurRadius<s.radius))return "Invalid";
    if(row.timber===false)return "TimberRequired";
    const dimensions=stock.getSize(new Vector3()),top=stock.max.z;
    if(Math.abs(point.z-top)>1e-8*dimensions.z)return "Datum";
    const safeBed=new Box3(stock.min.clone().add(new Vector3(s.radius+s.edgeWeb,s.radius+s.edgeWeb,0)),stock.max.clone().sub(new Vector3(s.radius+s.edgeWeb,s.radius+s.edgeWeb,0)));
    if(!safeBed.containsPoint(new Vector3(point.x,point.y,top)))return "EdgeWeb";
    const floor=top-s.flatDepth,tip=floor-s.spurDepth,chuck=floor+s.projection;
    if(tip<stock.min.z+s.bottomWeb)return "BottomWeb";
    let lift=top+s.clearance-tip;
    if(lift>s.quillTravel)return "Travel";
    if(chuck<top+s.clearance)return "ChuckClearance";
    for(const f of fixtures)for(const [radius,bottom,upper] of [
        [s.radius,floor,top],[s.spurRadius,tip,floor],[s.chuckRadius,chuck,chuck+s.chuckHeight],
    ]){
        if(f.min.z>upper+lift||f.max.z<bottom)continue;
        const axis=new Vector3(point.x,point.y,f.min.z);
        if(f.distanceToPoint(axis)<=radius)return "Obstruction";
    }
    const cut=trapezoid(s.radius,s.radius,s.flatDepth)+trapezoid(s.spurRadius,0,s.spurDepth);
    for(const [a,b] of [[floor,fixture.nominal.floor],[tip,fixture.nominal.point],[chuck,fixture.nominal.chuck]])assert(Math.abs(a-shift.z-b)<1e-12,row.id);
    assert(Math.abs(cut-fixture.nominal.volume)<2e-11,row.id+" volume "+cut);
    return "Ok";
}
for(const row of fixture.cases)assert.equal(inspect(row),row.expect,row.id);
console.log("Passed "+fixture.cases.length+" neutral Forstner cases with the Three.js mesh oracle.");
