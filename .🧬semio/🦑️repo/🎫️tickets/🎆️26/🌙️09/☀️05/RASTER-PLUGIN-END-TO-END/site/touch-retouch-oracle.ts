import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./touch-retouch.fixture.json" with {type:"json"};
type Pixels={data:Buffer;info:{width:number;height:number;channels:number}};

/** 🎨️ Encodes a known single source pixel on an opaque background. */
export async function touchRetouchInput():Promise<Buffer>{
  const {width,height}=fixture.image,data=Buffer.alloc(width*height*4);
  for(let i=0;i<width*height;i++)data.set(fixture.background,i*4);
  data.set(fixture.sourceColor,(fixture.source.y*width+fixture.source.x)*4);
  return sharp(data,{raw:{width,height,channels:4}}).png().toBuffer();
}

/** 🖼️ Independently composes the known source pixel at the destination. */
export async function touchRetouchOracle(before:Pixels):Promise<Buffer>{
  const {width,height,channels}=before.info;assert.deepEqual([width,height,channels],[fixture.canvas.width,fixture.canvas.height,4]);
  const left=(width-fixture.image.width)/2,top=(height-fixture.image.height)/2;
  const at=(x:number,y:number)=>((top+y)*width+left+x)*4;
  const source=before.data.subarray(at(fixture.source.x,fixture.source.y),at(fixture.source.x,fixture.source.y)+4);
  const destination=before.data.subarray(at(fixture.destination.x,fixture.destination.y),at(fixture.destination.x,fixture.destination.y)+4);
  assert.deepEqual([...source],fixture.sourceColor);assert.deepEqual([...destination],fixture.background);
  return sharp(before.data,{raw:{width,height,channels:4}}).composite([{input:Buffer.from(source),raw:{width:1,height:1,channels:4},left:left+fixture.destination.x,top:top+fixture.destination.y}]).raw().toBuffer();
}
