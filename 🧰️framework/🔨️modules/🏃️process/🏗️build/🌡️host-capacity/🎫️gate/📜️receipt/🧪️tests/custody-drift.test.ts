import {expect,test} from "bun:test";
import {isDeepStrictEqual} from "node:util";
import fixture from "./custody-drift.json" with {type:"json"};

test("custody drift vectors agree with an independent deep comparison",()=>{
 const owner:Record<string,unknown>=fixture.owner;
 for(const {id,set,field} of fixture.cases){
  const row=Object.fromEntries(Object.entries({...owner,...set}).filter(([,value])=>value!==null));
  expect(fixture.fields.find(name=>!isDeepStrictEqual(row[name],owner[name]))??null,id).toBe(field);
 }
});
