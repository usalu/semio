import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createNativeImageReclaimPortV1,createNativeImageLinuxReclaimPortV1,createNativeImageWindowsReclaimPortV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import fixture from "./image-reclaim-platform.json" with {type:"json"};
test("only an authored platform reclaim contract can create a port",()=>{
 expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:5}}},fixture)).toBe(true);
 const db=new Database(":memory:");let effects=0;const run=async()=>{effects++;return "";};
 try{for(const row of fixture.cases){const expected=(db.query("select ? = 'darwin'").values(row.platform)[0] as number[])[0]===1;expect(row.available).toBe(expected);expect(createNativeImageReclaimPortV1(row.platform,{image:"/fake",cwd:"/",run})!==null).toBe(expected);}expect(()=>createNativeImageLinuxReclaimPortV1({image:"/fake",run})).toThrow();expect(()=>createNativeImageWindowsReclaimPortV1({image:"/fake",run})).toThrow();expect(effects).toBe(0);}finally{db.close();}
});
