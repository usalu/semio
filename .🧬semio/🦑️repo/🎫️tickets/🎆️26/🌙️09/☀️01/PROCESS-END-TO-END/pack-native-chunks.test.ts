import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🧪️tests/🧫️fixtures/🌧️native-chunks/🔣️.json";

test("native chunk fixture satisfies the independent schema and byte-window oracle", () => {
 const schema = {type:"object",additionalProperties:false,required:["cases","fieldId","windows"],properties:{fieldId:{const:1},windows:{const:[1,7,64]},cases:{type:"array",minItems:3,items:{type:"object",additionalProperties:false,required:["name","chunks","text"],properties:{name:{type:"string",minLength:1},chunks:{type:"array",items:{type:"string"}},text:{type:"string"}}}}}};
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases){
  const joined=Buffer.concat(row.chunks.map(chunk=>Buffer.from(chunk,"utf8"))), expected=Buffer.from(row.text,"utf8");
  expect(joined.equals(expected)).toBe(true);
  for(const width of fixture.windows){
   const decoder=new TextDecoder("utf-8",{fatal:true});let text="";
   for(let offset=0;offset<joined.length;offset+=width)text+=decoder.decode(joined.subarray(offset,offset+width),{stream:true});
   expect(text+decoder.decode()).toBe(row.text);
  }
 }
 expect(fixture.cases.some(row=>row.chunks.length===0)).toBe(true);
 expect(fixture.cases.some(row=>Buffer.byteLength(row.text)>row.text.length)).toBe(true);
});
