import assert from "node:assert/strict";
import {Box3,Plane,ShapeUtils,Vector2,Vector3} from "three";
const corpus=await Bun.file(new URL("./deburring-machine-edge-chamfer.json",import.meta.url)).json();
const vector=a=>new Vector3(...a);
const make=(b,translation)=>new Box3(...b.map(vector)).translate(translation);
const close=(a,b)=>Math.abs(a-b)<=1e-10;
const valid=b=>b.getSize(new Vector3()).toArray().every(n=>Number.isFinite(n)&&n>0);
const pad=b=>b.clone().expandByScalar(1e-10);
const sides={
    MinX:{along:"y",inward:"x",sign:1},
    MaxX:{along:"y",inward:"x",sign:-1},
    MinY:{along:"x",inward:"y",sign:1},
    MaxY:{along:"x",inward:"y",sign:-1},
};
function corners(box){
    return ["min","max"].flatMap(x=>["min","max"].flatMap(y=>["min","max"].map(z=>new Vector3(box[x].x,box[y].y,box[z].z))));
}
function oracle(row){
    const shift=vector(row.shift??[0,0,0]),stock=make(row.stock??corpus.stock,shift);
    const d=vector(row.datum??corpus.datum).add(shift),tool={...corpus.tool,...row.tool},w={...corpus.fixture,...row.fixture};
    const seat=make(w.support,shift),travel=make(w.travel,shift),occupied=(row.occupied??[]).map(b=>make(b,shift));
    if((row.material??corpus.material)!=="MildSteel")return {result:"Material"};
    if(![stock,seat,travel,...occupied].every(valid))return {result:"Invalid"};
    const {along,inward,sign}=sides[row.side??corpus.side],edge=stock[sign>0?"min":"max"][inward];
    if(!close(d[inward],edge)||!close(d.z,stock.max.z)||d[along]<stock.min[along]||d[along]>stock.max[along])return {result:"Edge"};
    const dims=stock.getSize(new Vector3()),length=dims[along];
    if(tool.edgeLength<.02||tool.edgeLength>1||!close(tool.edgeLength,length))return {result:"Length"};
    const a=tool.chamferWidth,b=tool.chamferDepth;
    if(Math.min(a,b)<.0005||Math.max(a,b)>.005||dims.z+1e-10<4*b||dims[inward]<=a)return {result:"Web"};
    const frame=(s,u,z)=>new Vector3().setComponent(along==="x"?0:1,stock.min[along]+s).setComponent(inward==="x"?0:1,edge+sign*u).setZ(stock.max.z+z);
    const edge0=frame(0,0,0),base=frame(0,0,-b),rim=frame(0,a,0),tip=frame(length,0,-b);
    const tilt=frame(0,a,-b).sub(base).angleTo(rim.clone().sub(base));
    if(b>a||tilt<tool.minimumTilt||tilt>tool.maximumTilt)return {result:"Tilt"};
    const plane=new Plane().setFromCoplanarPoints(base,rim,tip);
    if(plane.distanceToPoint(edge0)<0)plane.negate();
    const lip=plane.distanceToPoint(edge0),bevel=base.distanceTo(rim),speed=2*Math.PI*tool.faceRadius*tool.spindleHz;
    const lengths=["faceRadius","faceThickness","guardRadius","guardSetback","guardDepth","entryClearance","spindleHz","feedSpeed"];
    if(!lengths.every(k=>Number.isFinite(tool[k])&&tool[k]>0)||speed<1||speed>20||tool.feedSpeed<.001||tool.feedSpeed>.040
       ||tool.faceRadius<bevel||tool.guardRadius<tool.faceRadius||tool.guardSetback<tool.faceThickness||tool.guardSetback<=lip)return {result:"Tool"};
    if(!w.locked||!w.guarded||!w.extractionConfirmed)return {result:"Fixture"};
    const bed=[new Vector3(stock.min.x+dims.x*.2,stock.min.y+dims.y*.2,seat.max.z),new Vector3(stock.max.x-dims.x*.2,stock.max.y-dims.y*.2,seat.max.z)];
    if(!close(seat.max.z,stock.min.z)||!bed.every(p=>seat.containsPoint(p))
       ||corners(seat).some(p=>plane.distanceToPoint(p)>=0))return {result:"Support"};
    const center=base.clone().lerp(rim,.5),cross=rim.clone().sub(base).normalize(),direction=tip.clone().sub(base).normalize();
    const lead=tool.faceRadius+tool.entryClearance;
    function envelope(radius,setback,thickness){
        const points=[-lead-radius,length+lead+radius].flatMap(s=>[-radius,radius].flatMap(u=>[setback,setback+thickness].map(n=>
            center.clone().addScaledVector(direction,s).addScaledVector(cross,u).addScaledVector(plane.normal,n))));
        return new Box3().setFromPoints(points);
    }
    const wheel=envelope(tool.faceRadius,0,tool.faceThickness),guard=envelope(tool.guardRadius,tool.guardSetback,tool.guardDepth);
    if(!pad(travel).containsBox(wheel)||!pad(travel).containsBox(guard))return {result:"Travel"};
    if(occupied.some(box=>corners(box).some(p=>(wheel.intersectsBox(box)&&plane.distanceToPoint(p)>=0)
        ||(guard.intersectsBox(box)&&plane.distanceToPoint(p)>=tool.guardSetback))))return {result:"Obstruction"};
    const cut=ShapeUtils.area([new Vector2(0,0),new Vector2(0,-b),new Vector2(a,0)])*length;
    return {result:"Ok",removed:Math.abs(cut),retained:dims.x*dims.y*dims.z-Math.abs(cut)};
}
for(const row of corpus.cases){
    const result=oracle(row);
    assert.equal(result.result,row.expect,row.id);
    for(const [k,v] of Object.entries(row.reference??{}))assert(Math.abs(result[k]-v)<4e-13,row.id+" "+k);
}
console.log(corpus.cases.length+" external-edge chamfer cases passed the independent Three.js wheel and prism oracle.");
