import {expect,test} from "bun:test";
import sharp from "sharp";
import fixture from "./raster-wand.fixture.json" with {type:"json"};
import {wandInput,wandOracle} from "./raster-wand-gate.ts";

test("the neutral disconnected islands and Sharp oracle distinguish contiguous from global",async()=>{
  const {width,height}=fixture.canvas, original=Buffer.alloc(width*height*4);
  const image=await sharp(await wandInput()).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([image.info.width,image.info.height,image.info.channels]).toEqual([fixture.image.width,fixture.image.height,4]);
  for(let y=0;y<image.info.height;y++)for(let x=0;x<image.info.width;x++)image.data.copy(original,((y+(height-image.info.height)/2)*width+x+(width-image.info.width)/2)*4,(y*image.info.width+x)*4,(y*image.info.width+x+1)*4);
  for(const contiguous of [true,false]){
    const expected=Buffer.from(original);
    for(const rect of fixture.islands.slice(0,contiguous?1:2))for(let y=rect.top;y<rect.top+rect.height;y++)for(let x=rect.left;x<rect.left+rect.width;x++)expected.fill(0,((y+(height-image.info.height)/2)*width+x+(width-image.info.width)/2)*4,((y+(height-image.info.height)/2)*width+x+(width-image.info.width)/2)*4+4);
    expect(await wandOracle({data:original,info:{width,height,channels:4}},contiguous)).toEqual(expected);
  }
});
