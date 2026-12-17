import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import sharp from "sharp";
const f=JSON.parse(await readFile(new URL("./brush-cap-browser-fixture.json",import.meta.url),"utf8"));
const owned=JSON.parse(await readFile("🧰️framework/🔨️modules/🔲️pixels/✍️editing/🧪️tests/🧫️fixtures/brush-cap.json","utf8"));assert.deepEqual(owned,f);
const vertices=[f.first];for(const y of f.bandY){if(vertices.at(-1)[1]!==y)vertices.push([vertices.at(-1)[0],y]);for(let p=0;p<f.passesPerBand;p++)vertices.push([p%2===0?f.right:f.left,y]);}
const points=[vertices[0]];for(let i=1;i<vertices.length;i++){const a=vertices[i-1],b=vertices[i],n=Math.ceil(Math.hypot(b[0]-a[0],b[1]-a[1])/f.maximumStep);for(let j=1;j<=n;j++)points.push([a[0]+(b[0]-a[0])*j/n,a[1]+(b[1]-a[1])*j/n]);}
points.length=f.expectedStreamPoints;
for(const hardness of [1,0.35]){
  const size=16,radius=size/2,width=128,height=128,source=[23,120,80,255],color=[40,120,220,255],opacity=0.65;
  const output=Buffer.alloc(width*height*4);let full=0,early=0,sweepFull=0,sweepEarly=0;
  const minX=Math.max(0,Math.floor(Math.min(...points.map(p=>p[0]))-radius)),maxX=Math.min(width-1,Math.ceil(Math.max(...points.map(p=>p[0]))+radius)),minY=Math.max(0,Math.floor(Math.min(...points.map(p=>p[1]))-radius)),maxY=Math.min(height-1,Math.ceil(Math.max(...points.map(p=>p[1]))+radius));
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
    const row=points.map((to,i)=>({to,from:points[Math.max(0,i-1)]})).filter(({to,from})=>y+.5>=Math.min(from[1],to[1])-radius&&y+.5<=Math.max(from[1],to[1])+radius);
    const rowLow=row.length?Math.min(...row.map(({to,from})=>Math.min(to[0],from[0])-radius)):0,rowHigh=row.length?Math.max(...row.map(({to,from})=>Math.max(to[0],from[0])+radius)):0;const low=row.length?Math.max(minX,Math.max(0,Math.floor(rowLow)-1)):minX,high=row.length?Math.min(maxX+1,Math.max(0,Math.ceil(rowHigh)+2)):minX;
    const inSweep=y>=minY&&y<=maxY&&x>=low&&x<high;let max=0,firstFull=-1;for(let i=0;i<points.length;i++){
      const to=points[i],from=points[Math.max(0,i-1)],px=x+.5,py=y+.5;
      if(py<Math.min(from[1],to[1])-radius||py>Math.max(from[1],to[1])+radius)continue;
      full++;if(firstFull<0)early++;if(inSweep){sweepFull++;if(firstFull<0)sweepEarly++;}
      if(px<Math.min(from[0],to[0])-radius||px>Math.max(from[0],to[0])+radius)continue;
      const dx=to[0]-from[0],dy=to[1]-from[1],len=dx*dx+dy*dy,t=len?Math.max(0,Math.min(1,((px-from[0])*dx+(py-from[1])*dy)/len)):0;
      const distance=Math.hypot(px-from[0]-t*dx,py-from[1]-t*dy),core=radius*hardness;
      const c=distance>radius?0:distance<=core?255:Math.round(255*(radius-distance)/(radius-core));max=Math.max(max,c);if(max===255&&firstFull<0)firstFull=i;
    }
    const alpha=max/255*opacity;let offset=(y*width+x)*4;
    for(let c=0;c<3;c++)output[offset+c]=Math.round(color[c]*alpha+source[c]*(1-alpha));output[offset+3]=255;
  }
  const png=await sharp(output,{raw:{width,height,channels:4}}).png().toBuffer(),roundtrip=await sharp(png).ensureAlpha().raw().toBuffer();assert(output.equals(roundtrip));
  const probes=[[24,30],[60,30],[100,30],[24,60],[60,60],[100,60],[24,95],[60,95],[100,95],[10,115],[24,23],[24,22]].map(([x,y])=>({x,y,rgba:[...output.subarray((y*width+x)*4,(y*width+x+1)*4)]}));
  const expected=f.workCases.find((row:{hardness:number})=>row.hardness===hardness);assert.deepEqual(probes.find(p=>p.x===24&&p.y===23)?.rgba,expected.edge23);assert.deepEqual(probes.find(p=>p.x===24&&p.y===22)?.rgba,expected.edge22);assert.deepEqual(probes.find(p=>p.x===10&&p.y===115)?.rgba,f.source);assert(sweepEarly+(maxY-minY+1)*points.length<expected.maxWork);assert(sweepFull+(maxY-minY+1)*points.length>expected.maxWork);
  console.log(JSON.stringify({hardness,points:points.length,fullSegmentTests:full,earlySegmentTests:early,sweepFull:sweepFull+(maxY-minY+1)*points.length,sweepEarly:sweepEarly+(maxY-minY+1)*points.length,probes}));
}
