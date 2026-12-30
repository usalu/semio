import {test, expect} from "bun:test";
import fixture from "./dwg-classes-utf16-contract.json" with {type:"json"};
const units = (row:any) => row.repeat === undefined ? row.units : Array(row.count).fill(row.repeat);
function independent(row:any) {
 const input=units(row);
 if(input.length<row.count)return {error:"underflow"};
 const bytes=new Uint8Array(row.count*2);for(let i=0;i<row.count;i++){bytes[2*i]=input[i]&255;bytes[2*i+1]=input[i]>>>8}
 try{return {text:new TextDecoder("utf-16le",{fatal:true,ignoreBOM:true}).decode(bytes)}}
 catch{return {error:"utf16"}}
}
function chunked(row:any,q:number) {
 const input=units(row), copy:number[]=[];
 for(let i=0;i<row.count;i+=q){
  const n=Math.min(q,row.count-i);
  if(input.length<i+n)return {error:"underflow"};
  copy.push(...input.slice(i,i+n));
 }
 let result="", high:number|null=null;
 for(let i=0;i<copy.length;i+=q){
  for(const u of copy.slice(i,i+q)){
   if(high!==null){if(u<0xdc00||u>0xdfff)return {error:"utf16"};result+=String.fromCodePoint(0x10000+((high-0xd800)<<10)+(u-0xdc00));high=null}
   else if(u>=0xd800&&u<=0xdbff)high=u;
   else if(u>=0xdc00&&u<=0xdfff)return {error:"utf16"};
   else result+=String.fromCharCode(u);
  }
 }
 if(high!==null)return {error:"utf16"};
 return {text:result};
}
test("chunked UTF-16 matches independent fatal decoder and underflow precedence",()=>{
 for(const row of fixture.cases){
  const a=independent(row),b=chunked(row,fixture.chunkUnits);
  expect(b).toEqual(a);
  if("error" in row)expect(b).toEqual({error:row.error});
  else if("text" in row)expect(b).toEqual({text:row.text});
  else expect((b as {text:string}).text.length).toBe(row.textLength);
 }
});
