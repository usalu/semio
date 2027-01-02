import {test} from "bun:test";
import {strict as assert} from "node:assert";
import {createCanvas,loadImage,Path2D,DOMMatrix} from "@napi-rs/canvas";
import {drawSceneNode} from "../../🎨️paint/🟦️.ts";
import law from "../🧫️fixtures/🎨️paint/pattern-zero.json";

test("zero-opacity normal pattern does no pattern or path work and masks remain exact",async()=>{
 const oldPath=Object.getOwnPropertyDescriptor(globalThis,"Path2D"),oldMatrix=Object.getOwnPropertyDescriptor(globalThis,"DOMMatrix");let paths=0;
 class CountedPath extends Path2D {constructor(...args:ConstructorParameters<typeof Path2D>){super(...args);paths++;}}
 Object.assign(globalThis,{Path2D:CountedPath,DOMMatrix});
 try{
  const tile=createCanvas(2,2),tileContext=tile.getContext("2d");tileContext.fillStyle="red";tileContext.fillRect(0,0,2,2);const image=await loadImage(tile.toBuffer("image/png"));
  for(const row of law.cases){
   paths=0;const [w,h]=law.canvas,[x,y,rw,rh]=law.rect,actual=createCanvas(w!,h!).getContext("2d"),reference=createCanvas(w!,h!).getContext("2d");
   for(const c of [actual,reference]){c.fillStyle=law.background;c.fillRect(0,0,w!,h!);}
   const segments=[{kind:"move",to:[x,y]},{kind:"line",to:[x!+rw!,y]},{kind:"line",to:[x!+rw!,y!+rh!]},{kind:"line",to:[x,y!+rh!]},{kind:"close"}],pattern={kind:"pattern",asset:"tile",width:2,height:2,opacity:row.opacity},layer:any={segments,blendMode:row.blend};
   if(row.slot==="fill")layer.fill=pattern;else layer.stroke={width:4,paint:pattern};
   const native=actual.createPattern.bind(actual);let patterns=0;actual.createPattern=(...args:Parameters<typeof native>)=>{patterns++;return native(...args);};
   drawSceneNode(actual as any,layer,new Map([["source",image]]) as any,1,new Map([["tile","source"]]));
   const path=new Path2D();path.rect(x!,y!,rw!,rh!);reference.globalCompositeOperation=row.blend==="maskAlpha"?"destination-in":"source-over";reference.globalAlpha=row.opacity;reference.imageSmoothingEnabled=false;
   const refPattern=reference.createPattern(image,"repeat")!;if(row.slot==="fill"){reference.fillStyle=refPattern;reference.fill(path,"evenodd");}else{reference.strokeStyle=refPattern;reference.lineWidth=4;reference.stroke(path);}
   assert.equal(patterns,row.patterns,`${row.name}: patterns`);assert.equal(paths,row.paths,`${row.name}: paths`);assert.deepEqual(actual.getImageData(0,0,w!,h!).data,reference.getImageData(0,0,w!,h!).data,row.name);
  }
 }finally{if(oldPath)Object.defineProperty(globalThis,"Path2D",oldPath);else Reflect.deleteProperty(globalThis,"Path2D");if(oldMatrix)Object.defineProperty(globalThis,"DOMMatrix",oldMatrix);else Reflect.deleteProperty(globalThis,"DOMMatrix");}
});
