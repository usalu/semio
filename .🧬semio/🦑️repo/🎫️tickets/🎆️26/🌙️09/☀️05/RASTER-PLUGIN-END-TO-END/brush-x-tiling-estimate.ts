import {readFile} from "node:fs/promises";
import assert from "node:assert/strict";
const path=process.argv[2];assert(path,"pass the captured browser log");
const raw=await readFile(path,"utf8"),start=raw.indexOf('[BRUSH TRACE] '),end=raw.indexOf('[TYPED PAGES]',start);
assert(start>=0&&end>start);const trace=raw.slice(start,end),x=trace.match(/"xs":(\[[^\]]+\])/),y=trace.match(/"ys":(\[[^\]]+\])/);
assert(x&&y);const xs=JSON.parse(x[1]!),ys=JSON.parse(y[1]!);assert.equal(xs.length,2048);assert.equal(ys.length,2048);const points=xs.map((v:number,i:number)=>[v,ys[i]] as const);
for(const size of [3,24])for(const hardness of [1,0.35]){
  const radius=size/2,w=128,h=128;
  const minX=Math.max(0,Math.floor(Math.min(...xs)-radius)),maxX=Math.min(w-1,Math.ceil(Math.max(...xs)+radius));
  const minY=Math.max(0,Math.floor(Math.min(...ys)-radius)),maxY=Math.min(h-1,Math.ceil(Math.max(...ys)+radius));
  const rows=[];for(let y=minY;y<=maxY;y++){
    const candidates=[];let lo=Infinity,hi=-Infinity,py=y+.5;
    for(let i=0;i<points.length;i++){const a=points[Math.max(0,i-1)]!,b=points[i]!;if(py<Math.min(a[1],b[1])-radius||py>Math.max(a[1],b[1])+radius)continue;candidates.push(i);lo=Math.min(lo,Math.min(a[0],b[0])-radius);hi=Math.max(hi,Math.max(a[0],b[0])+radius);}
    const from=candidates.length?Math.max(minX,Math.max(0,Math.floor(lo)-1)):minX,to=candidates.length?Math.min(maxX+1,Math.max(0,Math.ceil(hi)+2)):minX;rows.push({y,candidates,from,to});
  }
  function coverage(i:number,x:number,y:number){const a=points[Math.max(0,i-1)]!,b=points[i]!,px=x+.5,py=y+.5;if(px<Math.min(a[0],b[0])-radius||px>Math.max(a[0],b[0])+radius||py<Math.min(a[1],b[1])-radius||py>Math.max(a[1],b[1])+radius)return 0;let dx=b[0]-a[0],dy=b[1]-a[1],len=dx*dx+dy*dy,t=len?Math.max(0,Math.min(1,((px-a[0])*dx+(py-a[1])*dy)/len)):0,dist=Math.hypot(px-a[0]-t*dx,py-a[1]-t*dy),core=radius*hardness;return dist>radius?0:dist<=core?255:Math.round(255*(radius-dist)/(radius-core));}
  const scan=(tile:number)=>{let tests=0,binChecks=0,binWrites=0,pixelUnits=0,maxCandidates=0;let result=new Uint8Array(w*h);
    for(const row of rows){const span=tile||Math.max(1,row.to-row.from);
      for(let begin=row.from;begin<row.to;begin+=span){let stop=Math.min(row.to,begin+span),bins:number[]=[];
        if(tile){for(const i of row.candidates){binChecks++;const a=points[Math.max(0,i-1)]!,b=points[i]!;if(stop-1+.5<Math.min(a[0],b[0])-radius||begin+.5>Math.max(a[0],b[0])+radius)continue;bins.push(i);binWrites++;}}else bins=row.candidates;
        maxCandidates=Math.max(maxCandidates,bins.length);
        for(let x=begin;x<stop;x++){let cov=0;for(const i of bins){tests++;cov=Math.max(cov,coverage(i,x,row.y));if(cov===255)break;}result[row.y*w+x]=cov;pixelUnits++;}
      }
    }return {tests,binChecks,binWrites,pixelUnits,maxCandidates,result};};
  const base=scan(0),summaries=[];for(const t of [4,8,16,32]){const v=scan(t);assert.deepEqual(v.result,base.result);summaries.push({tile:t,tests:v.tests,binChecks:v.binChecks,binWrites:v.binWrites,totalTestsAndBinChecks:v.tests+v.binChecks,maxCandidates:v.maxCandidates});}
  console.log(JSON.stringify({size,hardness,rect:[minX,minY,maxX,maxY],rows:rows.length,rowScan:rows.length*points.length,baselineSegmentTests:base.tests,pixelUnits:base.pixelUnits,maxRowCandidates:base.maxCandidates,tiles:summaries}));
}
