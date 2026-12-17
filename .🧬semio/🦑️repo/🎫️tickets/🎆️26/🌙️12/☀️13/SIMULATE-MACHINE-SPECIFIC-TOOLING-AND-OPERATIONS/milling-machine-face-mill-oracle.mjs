import assert from "node:assert/strict";
import {Box3,BoxGeometry,Line3,Vector3} from "three";
const corpus=await Bun.file(new URL("./milling-machine-face-mill.json",import.meta.url)).json();
const near=(a,b)=>Math.abs(a-b)<=1e-10;
const vec=p=>new Vector3(...p);
const range=(v,lo,hi)=>v>=lo&&v<=hi;
const mk=(p,d)=>new Box3(...p.map(vec)).translate(d);
const volume=(x,y,z)=>{
    const g=new BoxGeometry(x,y,z);
    const {width,height,depth}=g.parameters;
    g.dispose();
    return width*height*depth;
};
function oracle(row){
    const shift=vec(row.shift??[0,0,0]),stock=mk(row.stock??corpus.stock,shift);
    const point=vec(row.datum??corpus.datum).add(shift);
    const tool={...corpus.settings,...row.settings}, data={...corpus.setup,...row.setup};
    const table=mk(data.table,shift),support=mk(data.support,shift),travel=mk(data.spindleTravel,shift);
    const jawBoxes=data.jaws.map(p=>mk(p,shift));
    const occupied=(row.occupied??[]).map(b=>mk(b,shift));
    if(!["MildSteel","Aluminum"].includes(row.material??corpus.material))return {result:"Material"};
    if(![stock,table,support,travel,...jawBoxes,...occupied].every(box=>box.getSize(new Vector3()).toArray().every(n=>Number.isFinite(n)&&n>0)))return {result:"Invalid"};
    if(!(data.jawsLocked&&data.coolantFlow&&data.chipGuard))return {result:"Setup"};
    if(!near(point.z,stock.max.z)||!stock.clone().expandByVector(new Vector3(0,0,1e-10)).containsPoint(point))return {result:"Datum"};
    const stockSize=stock.getSize(new Vector3()),final=stock.max.z-tool.cutDepth;
    if(!range(tool.cutDepth,.0005,.010)||Math.min(stockSize.x,stockSize.y,stockSize.z-tool.cutDepth)<.0199999999)return {result:"Cut"};
    const radius=tool.cutterDiameter/2;
    const required=["minimumOverlap","cutterHeight","arborRadius","arborHeight","entryClearance","retractHeight","feedSpeed","retractSpeed"];
    if(!range(tool.cutterDiameter,.02,.2)||!range(tool.maximumPassDepth,.0005,.003)||!range(tool.spindleHz,5,120)
       ||!range(tool.inserts,2,16)||!Number.isInteger(tool.inserts)||!required.every(k=>tool[k]>0&&Number.isFinite(tool[k]))
       ||tool.arborRadius>radius||tool.minimumOverlap>=tool.cutterDiameter
       ||!range(2*Math.PI*radius*tool.spindleHz,.3,8)||!range(tool.feedSpeed/tool.spindleHz/tool.inserts,.000025,.00025))return {result:"Tool"};
    const flat=b=>{
        const copy=b.clone();
        copy.min.z=0;
        copy.max.z=0;
        return copy;
    };
    const padded=b=>b.clone().expandByScalar(1e-10);
    if(!near(support.min.z,table.max.z)||!near(support.max.z,stock.min.z)
       ||!padded(flat(support)).containsBox(flat(stock)))return {result:"Support"};
    const size=table.getSize(new Vector3());
    if(!(tool.tableWidth>0&&tool.tableDepth>0)||size.x>tool.tableWidth+1e-10||size.y>tool.tableDepth+1e-10
       ||![support,...jawBoxes].every(b=>padded(flat(table)).containsBox(flat(b))))return {result:"Table"};
    if(!near(jawBoxes[0].max.y,stock.min.y)||!near(jawBoxes[1].min.y,stock.max.y)||jawBoxes.some(j=>{
        const x=j.clone(),part=stock.clone();
        x.min.y=part.min.y;x.max.y=part.max.y;
        x.min.z=part.min.z;x.max.z=part.max.z;
        return !near(j.min.z,table.max.z)||j.max.z>final-.001||j.max.z-stock.min.z<.004||x.intersect(part).getSize(new Vector3()).x<stockSize.x/2;
    }))return {result:"Jaw"};
    const tracks=Math.ceil(stockSize.y/(2*radius-tool.minimumOverlap));
    if(tracks>128)return {result:"Tool"};
    const tracksY=Array.from({length:tracks+1},(_,i)=>stock.min.y+stockSize.y*i/tracks);
    const levels=Math.ceil(tool.cutDepth/tool.maximumPassDepth);
    const entry=stock.min.x-radius-tool.entryClearance,exit=stock.max.x+radius+tool.entryClearance;
    const raised=stock.max.z+tool.retractHeight;
    const toolShapes=[[radius,0,tool.cutterHeight],[tool.arborRadius,tool.cutterHeight,tool.arborHeight]];
    for(let depthIndex=1;depthIndex<=levels;depthIndex++){
        const z=stock.max.z-Math.min(tool.cutDepth,depthIndex*tool.maximumPassDepth);
        const points=[new Vector3(entry,tracksY[0],raised),new Vector3(entry,tracksY[0],z)];
        for(const [i,y] of tracksY.entries()){
            points.push(new Vector3(i%2?exit:entry,y,z),new Vector3(i%2?entry:exit,y,z));
        }
        const end=points.at(-1);
        points.push(end.clone().setZ(raised),new Vector3(entry,end.y,raised),new Vector3(entry,tracksY[0],raised));
        for(let i=1;i<points.length;i++){
            const start=points[i-1],end=points[i];
            const line=new Line3(start.clone().setZ(0),end.clone().setZ(0));
            for(const [r,offset,height] of toolShapes){
                const box=new Box3().setFromPoints([start,end]).expandByVector(new Vector3(r,r,0));
                box.min.z+=offset;box.max.z+=offset+height;
                if(!padded(travel).containsBox(box))return {result:"Travel"};
                for(const obstacle of [...occupied,...jawBoxes,support,table]){
                    if(box.min.z>obstacle.max.z||box.max.z<obstacle.min.z)continue;
                    const face=flat(obstacle),center=face.getCenter(new Vector3());
                    const axis=line.start.equals(line.end)?line.start:line.closestPointToPoint(center,true,new Vector3());
                    if(axis.distanceTo(face.clampPoint(axis,new Vector3()))<=r)return {result:"Obstruction"};
                }
            }
        }
        for(let i=0;i<=7;i++)for(let j=0;j<=16;j++){
            const xy=new Vector3(stock.min.x+stockSize.x*i/7,stock.min.y+stockSize.y*j/16,0);
            assert(tracksY.some(y=>{
                const pass=new Line3(new Vector3(entry,y,0),new Vector3(exit,y,0));
                return xy.distanceTo(pass.closestPointToPoint(xy,true,new Vector3()))<=radius+1e-10;
            }),"unreached face sample");
        }
    }
    return {result:"Ok",lanes:tracks+1,levels,volumeRemoved:volume(stockSize.x,stockSize.y,tool.cutDepth),
        volumeRetained:volume(stockSize.x,stockSize.y,stockSize.z-tool.cutDepth)};
}
for(const row of corpus.cases){
    const result=oracle(row);
    assert.equal(result.result,row.expect,row.id);
    for(const [k,v] of Object.entries(row.reference??{}))assert(Math.abs(result[k]-v)<4e-13,row.id+" "+k);
}
console.log(corpus.cases.length+" face mill cases passed the independent Three.js trajectory and volume oracle.");
