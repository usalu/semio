import {test,expect} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import {Database} from "bun:sqlite";
import corpus from "./cases.json";
import schema from "./schema.json";
import pngConstructor from "./png-constructor-cases.json";
import images from "./image-cases.json";

test("Raster declares one exact Structured workflow wire",()=>{
 expect(new Ajv({strict:true}).compile(schema)(corpus)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of corpus.cases){
  const result=db.query<{accepted:number},[string,string,string,string]>("SELECT ?1='image:in' AND ?2='2d.image' AND ?3='twoD' AND ?4='raster' AS accepted").get(row.port,row.schema,row.mediaClass,row.form)!;
  expect(Boolean(result.accepted)).toBe(row.accepted);
 }}finally{db.close();}
});

for (const row of pngConstructor.cases) {
 test(`Sharp rejects the PNG constructor fixture: ${row.name}`, async () => {
  await expect(sharp(Buffer.from(row.bytes)).metadata()).rejects.toThrow("Input buffer contains unsupported image format");
 });
}

for (const row of images.cases) {
 test(`Sharp PNG round-trip preserves the Raster fixture: ${row.name}`, async () => {
  const expected = Buffer.from(row.rgba);
  const input = await sharp(Buffer.from(row.base64, "base64")).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([input.info.width,input.info.height,input.data]).toEqual([row.width,row.height,expected]);
  const encoded = await sharp(expected,{raw:{width:row.width,height:row.height,channels:4}}).png().toBuffer();
  const output = await sharp(encoded).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([output.info.width,output.info.height,output.data]).toEqual([row.width,row.height,expected]);
 });
}
