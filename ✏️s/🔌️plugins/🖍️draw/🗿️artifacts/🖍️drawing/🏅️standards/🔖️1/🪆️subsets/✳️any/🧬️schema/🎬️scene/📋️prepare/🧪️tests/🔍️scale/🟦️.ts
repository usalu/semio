/** 🔍️ A PNG at another scale is the same drawing: blur, shadow, strokes, dashes, arrowheads, pattern tiles, mask edges and
 * crops all scale with it. Averaging two by two pixels of the larger export must give the smaller one. */
import {test,expect} from "bun:test";
import {binary64} from "@semio-tech/framework/value/ieee754";
import {stock,owned} from "../../../🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {DocumentRasterJob} from "../../🟦️.ts";
import fixture from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔍️scale/🔣️.json";
import traceRows from "../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🔣️.json";

const lift=(value:any):any=>typeof value==="number"?binary64(value):Array.isArray(value)?value.map(lift):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([key,item])=>[key,lift(item)])):value;
const algorithms={maxWork:100000000,trace:traceRows[0]!.limits,booleans:{tolerance:.005,epsilon:1e-8,maxDepth:32,maxReferences:256,maxEdges:65536,maxParameters:262144,maxAtomicEdges:65536,maxSegments:65536,maxRetainedSegments:262144,maxWork:100000000}};
type Picture={width:number;height:number;pixels:Uint8Array};

function exported(document:any,scale:number):Picture{
 const width=fixture.width*scale,height=fixture.height*scale,job=new DocumentRasterJob(owned({...document,layers:lift(document.layers)}),fixture.limits,{width,height,origin:[0,0],tolerance:.01,maxPixels:1000000,maxSourceBytes:100000},algorithms);
 job.setPixelScale(scale,scale);while(!job.advance(4096,stock(4096)).done){}
 return{width,height,pixels:job.result().pixels};
}
function halved(image:Picture):Picture{
 const width=image.width/2,height=image.height/2,pixels=new Uint8Array(width*height*4);
 for(let y=0;y<height;y++)for(let x=0;x<width;x++){
  const sum=[0,0,0,0];
  for(const[dx,dy]of[[0,0],[1,0],[0,1],[1,1]] as const){const at=((y*2+dy)*image.width+x*2+dx)*4,alpha=image.pixels[at+3]!;for(let c=0;c<3;c++)sum[c]!+=image.pixels[at+c]!*alpha;sum[3]!+=alpha;}
  for(let c=0;c<3;c++)pixels[(y*width+x)*4+c]=sum[3]?Math.round(sum[c]!/sum[3]!):0;pixels[(y*width+x)*4+3]=Math.round(sum[3]!/4);
 }
 return{width,height,pixels};
}
function difference(a:Picture,b:Picture):{mean:number;largest:number}{
 let total=0,largest=0;
 for(let at=0;at<a.pixels.length;at+=4){
  let worst=Math.abs(a.pixels[at+3]!-b.pixels[at+3]!);
  for(let c=0;c<3;c++)worst=Math.max(worst,Math.abs(a.pixels[at+c]!*a.pixels[at+3]!-b.pixels[at+c]!*b.pixels[at+3]!)/255);
  total+=worst;largest=Math.max(largest,worst);
 }
 return{mean:total/(a.pixels.length/4),largest};
}

for(const row of fixture.cases)test("export scale: "+row.name,()=>{
 const[one,two,half]=fixture.scales.map(scale=>exported(row.document,scale)) as [Picture,Picture,Picture];
 expect(one.pixels.some((value,at)=>at%4===3&&value>0)).toBe(true);
 for(const[larger,smaller]of[[two,one],[one,half]] as const){
  const result=difference(halved(larger),smaller);expect(result.mean).toBeLessThanOrEqual(row.mean);expect(result.largest).toBeLessThanOrEqual(row.largest);
 }
});
