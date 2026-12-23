/** 🧪️ The shared tile laws are schema valid and their source-over expectation agrees with libvips through Sharp. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import adjust from "../../../🎛️adjust/🧬️schema/🔣️.json";

test("tile law fixture matches its schema",()=>{
  const validate=new Ajv({strict:false,validateSchema:false}).addSchema({...adjust,$id:new URL(adjust.$id,schema.$id).href}).compile(schema);
  expect(validate(fixture)).toBe(true);
});
test("plain source-over of offset translucent layers matches Sharp",async()=>{
  const {width,height,layers,expected}=fixture.sourceOver;
  const inputs=layers.map(layer=>{
    const [left,top]=layer.at as [number,number];
    const w=Math.min(layer.width,width-left),h=Math.min(layer.height,height-top);
    const pixels=Buffer.alloc(w*h*4);
    for(let y=0;y<h;y++)pixels.set(layer.pixels.slice(y*layer.width*4,(y*layer.width+w)*4),y*w*4);
    return {input:pixels,raw:{width:w,height:h,channels:4 as const},left,top};
  });
  const oracle=await sharp({create:{width,height,channels:4,background:{r:0,g:0,b:0,alpha:0}}}).composite(inputs).raw().toBuffer();
  expect(oracle.length).toBe(expected.length);
  for(let i=0;i<expected.length;i++)expect(Math.abs(oracle[i]!-expected[i]!)).toBeLessThanOrEqual(1);
});
