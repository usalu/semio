/** 🧪️ Stored files stand upright and reach a page exactly as `sharp` reads them. */
import {describe,expect,test} from "bun:test";
import sharp from "sharp";
import {dctComponents,uprightMatrix,type ScenePicture} from "../../🟦️.ts";

const stored={width:3,height:2,values:[10,60,110,160,210,250]};
const tagged=async(orientation:number)=>sharp(Buffer.from(stored.values.flatMap(value=>[value,value,value])),{raw:{width:3,height:2,channels:3}}).withMetadata({orientation}).png().toBuffer();

describe("scene pictures",()=>{
 for(const orientation of [1,2,3,4,5,6,7,8] as const)test(`orientation ${orientation} places every stored pixel where sharp does`,async()=>{
  const {data,info}=await sharp(await tagged(orientation)).rotate().raw().toBuffer({resolveWithObject:true});
  const [a,b,c,d,e,f]=uprightMatrix(orientation)??[1,0,0,1,0,0];
  stored.values.forEach((value,index)=>{
   const u=(index%3+0.5)/3,v=(Math.floor(index/3)+0.5)/2;
   const column=Math.floor((a*u+c*v+e)*info.width),row=Math.floor((b*u+d*v+f)*info.height);
   expect(data[(row*info.width+column)*info.channels]).toBe(value);
  });
 });
 test("only a grey or colour jpeg frame goes into a page unchanged",async()=>{
  const picture=(mediaType:ScenePicture["mediaType"],bytes:Uint8Array):ScenePicture=>({width:3,height:2,mediaType,orientation:1,bytes});
  const base=sharp(Buffer.alloc(18,128),{raw:{width:3,height:2,channels:3}});
  expect(dctComponents(picture("image/jpeg",await base.clone().jpeg().toBuffer()))).toBe(3);
  expect(dctComponents(picture("image/jpeg",await base.clone().jpeg({progressive:true}).toBuffer()))).toBe(3);
  expect(dctComponents(picture("image/jpeg",await base.clone().grayscale().toColourspace("b-w").jpeg().toBuffer()))).toBe(1);
  expect(dctComponents(picture("image/jpeg",await base.clone().toColourspace("cmyk").jpeg().toBuffer()))).toBeUndefined();
  expect(dctComponents(picture("image/png",await base.clone().png().toBuffer()))).toBeUndefined();
 });
});
