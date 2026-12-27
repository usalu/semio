/** 🧪️ Gradient, conic and pattern paint, masks, clips, group compositing and effects: PDFium pixels against the PNG painter. */
import {test,expect} from "bun:test";
import fixture from "../🧫️fixtures/🖼️paints-masks-effects.json";
import geometry from "../🧫️fixtures/🔏️digest-cases.json";
import {PdfWriteJob} from "../../🟦️.ts";
import {pdfPages} from "../🔮️oracle/🟦️.ts";
import {stock} from "../../../../../../../../../../🧬️schema/🎬️scene/🎨️paint/🧪️tests/🎟️funding/🟦️.ts";
import {RasterSceneJob} from "../../../../../../../../../../🧬️schema/🎬️scene/📷️raster/🟦️.ts";
import {resolvedSceneInput} from "../../../../../../../../../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import type {ScenePlanRead,ScenePlanNode} from "../../../../../../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";

const [,,width,height]=fixture.viewBox as [number,number,number,number];
function plan(row:typeof fixture.cases[number]):ScenePlanRead{
 const nodes=row.nodes.map((node:any,index):ScenePlanNode=>({id:node.id,sourcePath:[index],lockedAncestors:0,groups:node.groups,transform:node.transform,visible:true,opacity:node.opacity,blendMode:node.blendMode,content:{kind:"path",segments:node.segments,fillRule:node.fillRule??"nonzero",fill:node.fill,stroke:node.stroke}} as unknown as ScenePlanNode));
 return{assets:row.assets.map((asset:any)=>({id:asset.id,image:{width:asset.width,height:asset.height,pixels:Uint8Array.from(asset.pixels)}})),nodes};
}
function write(source:ScenePlanRead,maxOutputBytes=4194304):Buffer{
 const job=new PdfWriteJob(source,{viewBox:fixture.viewBox as [number,number,number,number],maxOutputBytes,maxWork:1e9});
 let done=false;for(let at=0;!done&&at<1e6;at++)done=job.advance(4096,stock(4096)).done;expect(done).toBe(true);
 const pages=job.result();return Buffer.concat(Array.from({length:pages.length},(_,index)=>Buffer.from(pages.at(index)!)));
}
function painted(source:ScenePlanRead):Uint8Array{
 const job=new RasterSceneJob(resolvedSceneInput(source,{width,height,origin:[0,0],tolerance:.05,maxPixels:1e7,maxSourceBytes:1e7}));
 let done=false;for(let at=0;!done&&at<1e6;at++)done=job.advance(4096,stock(4096)).done;expect(done).toBe(true);
 return job.result().pixels;
}
const over=(pixels:Uint8Array,x:number,y:number)=>{const at=(y*width+x)*4,alpha=pixels[at+3]!/255;return[0,1,2].map(channel=>Math.round(pixels[at+channel]!*alpha+255*(1-alpha)));};
for(const row of fixture.cases)test(`PDF paints, masks and effects: ${row.name}`,async()=>{
 const source=plan(row),bytes=write(source),text=bytes.toString("latin1");
 expect(write(source)).toEqual(bytes);
 for(const wanted of row.contains)expect(text).toContain(wanted);
 for(const absent of row.absent)expect(text).not.toContain(absent);
 for(const[token,count]of Object.entries(row.counts))expect(text.split(token).length-1).toBe(count);
 const[actual]=await pdfPages([bytes],width,height),reference=painted(source);
 for(const{at:[x,y],rgb}of row.samples){
  const pdf=[0,1,2].map(channel=>actual![(y!*width+x!)*4+channel]!),canvas=over(reference,x!,y!);
  for(let channel=0;channel<3;channel++){
   expect(Math.abs(pdf[channel]!-canvas[channel]!)).toBeLessThanOrEqual(fixture.channelTolerance);
   expect(Math.abs(pdf[channel]!-rgb[channel]!)).toBeLessThanOrEqual(fixture.channelTolerance);
  }
 }
},120000);
for(const limit of fixture.limits)test(`PDF output limit names its cause: ${limit.case}`,()=>{
 expect(()=>write(plan(fixture.cases.find(row=>row.name===limit.case)!),limit.maxOutputBytes)).toThrow(limit.reason);
});

/** 📐️ Share of pixels in percent whose worst channel differs by more than `tolerance`. */
const differing=(left:ArrayLike<number>,right:ArrayLike<number>,tolerance:number):number=>{let count=0;for(let at=0;at<left.length;at+=4)if(Math.max(Math.abs(left[at]!-right[at]!),Math.abs(left[at+1]!-right[at+1]!),Math.abs(left[at+2]!-right[at+2]!))>tolerance)count++;return count*400/left.length;};
/** 🧿️ The geometry cases whose bytes are recorded show the picture: PDFium agrees with the PNG painter over white on the whole page, anti-aliased edges aside. */
for(const row of geometry.cases)test(`PDF geometry pixels: ${row.name}`,async()=>{
 const side=geometry.viewBox[2]!,view=geometry.viewBox as [number,number,number,number];
 const source:ScenePlanRead={assets:[],nodes:row.nodes.map((node:any,index:number):ScenePlanNode=>({id:node.id,sourcePath:[index],lockedAncestors:0,groups:node.groups,transform:node.transform,visible:true,opacity:node.opacity,blendMode:node.blendMode,content:{kind:"path",segments:node.segments,fillRule:node.fillRule??"nonzero",fill:node.fill,stroke:node.stroke}} as unknown as ScenePlanNode))};
 const job=new PdfWriteJob(source,{viewBox:view,maxOutputBytes:4194304,maxWork:1e9}),raster=new RasterSceneJob(resolvedSceneInput(source,{width:side,height:side,origin:[0,0],tolerance:.05,maxPixels:1e7,maxSourceBytes:1e7}));
 for(const work of [job,raster]){let done=false;for(let at=0;!done&&at<1e6;at++)done=work.advance(4096,stock(4096)).done;expect(done).toBe(true);}
 const pages=job.result(),[actual]=await pdfPages([Buffer.concat(Array.from({length:pages.length},(_,index)=>Buffer.from(pages.at(index)!)))],side,side),painted=raster.result().pixels;
 const reference=Uint8Array.from(painted,(value,at)=>at%4===3?255:Math.round(value*painted[at-at%4+3]!/255+255-painted[at-at%4+3]!));
 expect(differing(reference,new Uint8Array(reference.length).fill(255),16)).toBeGreaterThan(0.2);
 expect(differing(actual!,reference,16)).toBeLessThan(0.2);
 expect(differing(actual!,reference,48)).toBeLessThan(0.1);
},120000);
