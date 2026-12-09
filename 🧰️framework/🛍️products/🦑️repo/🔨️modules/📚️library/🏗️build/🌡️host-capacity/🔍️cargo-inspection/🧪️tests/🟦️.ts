import {expect,test} from "bun:test";
import corpus from "./🔣️.json" with {type:"json"};
import requestCorpus from "../../../⌨️command/🦀️cargo/📥️request/🧪️tests/🔣️.json" with {type:"json"};
import {isolatedCargoInspectionArgumentsV1,readCargoInspectionRequestV1} from "../🟦️.ts";

for(const row of corpus.cases)test(row.name,()=>expect(isolatedCargoInspectionArgumentsV1(row.argv,{})).toBe(row.readonly));

test("the inspection reader answers the fields of the request vectors of the Rust parser",()=>{
 for(const row of requestCorpus.arguments){
  const read=readCargoInspectionRequestV1(row.argv,row.environment),expected=row.request;
  if(expected===null)expect(read,row.name).toBeUndefined();
  else expect(read,row.name).toEqual({store:expected.store,configuration:expected.configuration,kind:expected.kind,cargo:expected.cargo});
 }
});
