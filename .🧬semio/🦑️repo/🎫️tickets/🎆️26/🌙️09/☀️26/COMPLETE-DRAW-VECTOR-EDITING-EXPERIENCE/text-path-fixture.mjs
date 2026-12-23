// Adds the curve placements of the shared text-on-path fixture, computed with three.js as the independent curve library.
// Run from the repository root: node <this file> <fixture.json>
import {readFileSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
const three=createRequire(process.cwd()+"/package.json")("three");
const {CurvePath,LineCurve,CubicBezierCurve,EllipseCurve,Vector2}=three;
const v=(x,y)=>new Vector2(x,y),round=value=>Math.round(value*1000)/1000;
const paths={
  ellipse:{segments:[{kind:"move",to:[200,100]},{kind:"arc",rx:100,ry:50,rotation:0,largeArc:false,sweep:true,to:[0,100]},{kind:"arc",rx:100,ry:50,rotation:0,largeArc:false,sweep:true,to:[200,100]},{kind:"close"}],curves:[new EllipseCurve(100,100,100,50,0,2*Math.PI,false)],offsets:[0,120]},
  cubic:{segments:[{kind:"move",to:[0,0]},{kind:"cubic",ctrl1:[0,100],ctrl2:[200,100],to:[200,0]}],curves:[new CubicBezierCurve(v(0,0),v(0,100),v(200,100),v(200,0))],offsets:[0,90]},
  closed:{segments:[{kind:"move",to:[0,0]},{kind:"line",to:[100,0]},{kind:"line",to:[100,100]},{kind:"line",to:[0,100]},{kind:"close"}],curves:[new LineCurve(v(0,0),v(100,0)),new LineCurve(v(100,0),v(100,100)),new LineCurve(v(100,100),v(0,100)),new LineCurve(v(0,100),v(0,0))],offsets:[0,195]},
};
const baseline=[10,50],glyphs=[[10,20],[30,20],[110,24]];
const rows=[];
for(const [name,path] of Object.entries(paths)){
  const curve=new CurvePath();
  for(const part of path.curves){part.arcLengthDivisions=4000;curve.add(part);}
  const length=curve.getLength(),point=at=>curve.getPoint(at/length);
  for(const side of ["left","right"])for(const startOffset of [...path.offsets,Math.round(length)-40]){
    const placements=glyphs.map(([x,advance])=>{
      const along=startOffset+x+advance/2-baseline[0],at=side==="left"?along:length-along;
      if(along<0||along>length)return null;
      const centre=point(at),a=point(Math.max(0,at-0.01)),b=point(Math.min(length,at+0.01)),span=Math.hypot(b.x-a.x,b.y-a.y),flip=side==="left"?1:-1;
      return [round(centre.x),round(centre.y),round(flip*(b.x-a.x)/span),round(flip*(b.y-a.y)/span)];
    });
    rows.push({name:`${name} ${side} ${startOffset}`,path:name,side,startOffset,placements});
  }
}
const file=process.argv[2],fixture=JSON.parse(readFileSync(file,"utf8"));
fixture.curves={pointTolerance:0.5,tangentTolerance:0.01,baseline,glyphs,paths:Object.fromEntries(Object.entries(paths).map(([name,path])=>[name,path.segments])),cases:rows};
writeFileSync(file,JSON.stringify(fixture,null,1)+"\n");
console.log(rows.length,rows.flatMap(row=>row.placements).filter(value=>value===null).length);
