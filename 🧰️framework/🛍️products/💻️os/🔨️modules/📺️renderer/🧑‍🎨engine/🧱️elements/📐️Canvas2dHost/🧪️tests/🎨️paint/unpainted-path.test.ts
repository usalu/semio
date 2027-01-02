import {test} from "bun:test";
import {strict as assert} from "node:assert";
import {createCanvas,loadImage,Path2D,DOMMatrix} from "@napi-rs/canvas";
import {drawSceneNode} from "../../🎨️paint/🟦️.ts";
import law from "../🧫️fixtures/🎨️paint/unpainted-path.json";

test("unpainted paths avoid parsing while visible paths and clips still paint",async()=>{
 const old=Object.getOwnPropertyDescriptor(globalThis,"Path2D");let paths=0;
 class CountedPath extends Path2D {constructor(...args:ConstructorParameters<typeof Path2D>){super(...args);paths++;}}
 Object.assign(globalThis,{Path2D:CountedPath});
 try {
  const source=createCanvas(1,1),sourceContext=source.getContext("2d");sourceContext.fillStyle="red";sourceContext.fillRect(0,0,1,1);const image=await loadImage(source.toBuffer("image/png"));
  for(const row of law.cases){
   paths=0;const [width,height]=law.canvas,ctx=createCanvas(width!,height!).getContext("2d"),segments=[{kind:"move",to:[10,10]},...Array.from({length:law.duplicates},()=>({kind:"line",to:[70,10]})),{kind:"line",to:[70,70]},{kind:"line",to:[10,70]},{kind:"close"}];
   const pattern={kind:"pattern",asset:"missing",width:2,height:2},layer:any={segments};
   if(row.kind==="zero")layer.stroke={width:0,color:[1,0,0,1]};
   if(row.kind==="pending"||row.kind==="stroke")layer.fill=pattern;
   if(row.kind==="stroke")layer.stroke={width:2,color:[1,0,0,1]};
   if(row.kind==="solid")layer.fill={color:[1,0,0,1]};
   if(row.kind==="clipImage"){layer.clipPaths=[{segments}];layer.image={src:"image",width:80,height:80};}
   drawSceneNode(ctx as any,layer,new Map([["image",image]]) as any);
   const pixels=ctx.getImageData(0,0,width!,height!).data;assert.equal(paths,row.paths,`${row.name}: Path2D allocations`);assert.equal(pixels.some((v,i)=>i%4===3&&v>0),row.visible,`${row.name}: pixels`);
  }
 }finally{if(old)Object.defineProperty(globalThis,"Path2D",old);else Reflect.deleteProperty(globalThis,"Path2D");}
});

test("a pending pattern creates its path once when its image arrives",async()=>{
 const oldPath=Object.getOwnPropertyDescriptor(globalThis,"Path2D"),oldMatrix=Object.getOwnPropertyDescriptor(globalThis,"DOMMatrix");let paths=0;
 class CountedPath extends Path2D {constructor(...args:ConstructorParameters<typeof Path2D>){super(...args);paths++;}}
 Object.assign(globalThis,{Path2D:CountedPath,DOMMatrix});
 try{
  const source=createCanvas(1,1);source.getContext("2d").fillRect(0,0,1,1);const image=await loadImage(source.toBuffer("image/png"));
  const ctx=createCanvas(80,80).getContext("2d"),layer={segments:[{kind:"move",to:[10,10]},{kind:"line",to:[70,10]},{kind:"line",to:[70,70]},{kind:"line",to:[10,70]},{kind:"close"}],fill:{kind:"pattern",asset:"tile",width:2,height:2}} as Parameters<typeof drawSceneNode>[1],images=new Map(),sources=new Map([["tile","source"]]);
  drawSceneNode(ctx as any,layer,images,1,sources);assert.equal(paths,0);
  images.set("source",image);drawSceneNode(ctx as any,layer,images,1,sources);assert.equal(paths,1);assert.ok(ctx.getImageData(20,20,1,1).data[3]!>0);
  drawSceneNode(ctx as any,layer,images,1,sources);assert.equal(paths,1);
 }finally{if(oldPath)Object.defineProperty(globalThis,"Path2D",oldPath);else Reflect.deleteProperty(globalThis,"Path2D");if(oldMatrix)Object.defineProperty(globalThis,"DOMMatrix",oldMatrix);else Reflect.deleteProperty(globalThis,"DOMMatrix");}
});
