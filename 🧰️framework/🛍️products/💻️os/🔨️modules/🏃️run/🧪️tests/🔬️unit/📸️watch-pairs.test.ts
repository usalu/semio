import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./📸️watch-pairs.json";

test("watched Pack/SPR fixtures distinguish absent, empty and changing members",()=>{
 const member={type:["string","null"]},validate=new Ajv({allowUnionTypes:true}).compile({type:"array",items:{type:"object",additionalProperties:false,required:["firstPack","firstSpr","secondPack","secondSpr","historyRequired","accepted"],properties:{firstPack:member,firstSpr:member,secondPack:member,secondSpr:member,historyRequired:{type:"boolean"},accepted:{type:"boolean"}}}});
 expect(validate(cases)).toBe(true);
 for(const row of cases){const equal=(a:string|null,b:string|null)=>a===null?b===null:b!==null&&Buffer.from(a).equals(Buffer.from(b));expect(row.firstPack!==null&&(!row.historyRequired||row.firstSpr!==null)&&equal(row.firstPack,row.secondPack)&&equal(row.firstSpr,row.secondSpr)).toBe(row.accepted);}
});
