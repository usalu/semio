import { expect, test } from "bun:test";
import { createRequire } from "node:module";
import sharp from "sharp";
import fixture from "./preview-pixels.json" with {type:"json"};
import schema from "./preview-pixels.schema.json" with {type:"json"};
import { compareEllipsePngV1 } from "./preview-pixels";
const require=createRequire(import.meta.url), Ajv=require("ajv");
test("neutral ellipse comparison against independent PNG encoder",async()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const {width,height,ellipse}=fixture,base=Buffer.alloc(width*height*4,255);
 const encode=(bytes:Buffer)=>sharp(bytes,{raw:{width,height,channels:4}}).png().toBuffer();
 const before=await encode(base);
 for(const row of fixture.cases){
  const next=Buffer.from(base);
  for(const [x,y] of row.changed){const i=(y*width+x)*4;next[i]=0;next[i+1]=0;next[i+2]=0;}
  const encoded=await encode(next), result=compareEllipsePngV1(before,encoded,ellipse);
  const decoded=await sharp(encoded).ensureAlpha().raw().toBuffer();
  let differences=0;for(let i=0;i<base.length;i+=4)if([0,1,2,3].some(j=>Math.abs(base[i+j]-decoded[i+j])>=16))differences++;
  expect(result.inside+result.outside,row.name+" independent decoder").toBe(differences);
  expect(result.passed,row.name).toBe(row.passed);
 }
 const other=await sharp(Buffer.alloc(4*4*4,255),{raw:{width:4,height:4,channels:4}}).png().toBuffer();
 expect(()=>compareEllipsePngV1(before,other,ellipse)).toThrow();
});
