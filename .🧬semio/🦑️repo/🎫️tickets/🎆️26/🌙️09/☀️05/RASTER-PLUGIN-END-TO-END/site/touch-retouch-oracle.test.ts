import {expect,test} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./touch-retouch.fixture.json" with {type:"json"};
import schema from "./touch-retouch.schema.json" with {type:"json"};
import {touchRetouchInput,touchRetouchOracle} from "./touch-retouch-oracle.ts";

test("the neutral touch source and one-pixel clone match the Sharp oracle",async()=>{
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  const {width,height}=fixture.canvas,image=await sharp(await touchRetouchInput()).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([image.info.width,image.info.height,image.info.channels]).toEqual([fixture.image.width,fixture.image.height,4]);
  const data=Buffer.alloc(width*height*4),left=(width-image.info.width)/2,top=(height-image.info.height)/2;
  for(let y=0;y<image.info.height;y++)image.data.copy(data,((y+top)*width+left)*4,y*image.info.width*4,(y+1)*image.info.width*4);
  const expected=Buffer.from(data),at=((top+fixture.destination.y)*width+left+fixture.destination.x)*4;expected.set(fixture.sourceColor,at);
  const cloned=await touchRetouchOracle({data,info:{width,height,channels:4}});
 expect(cloned).toEqual(expected);
 expect([...data.subarray(at,at+4)]).toEqual(fixture.background);
 const undo=Buffer.from(cloned);
 undo.set(fixture.background,at);
 expect(undo).toEqual(data);
 expect(await touchRetouchOracle({data:undo,info:{width,height,channels:4}})).toEqual(cloned);
});
