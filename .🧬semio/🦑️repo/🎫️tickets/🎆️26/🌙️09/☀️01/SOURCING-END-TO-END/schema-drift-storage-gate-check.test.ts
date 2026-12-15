import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧬️schema/🔣️.json" with {type:"json"};
import scenarios from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
test("storage-gate FloorCase and ReuseCase validate the live fixtures",()=>{
  for(const [def,rows] of [["FloorCase",(scenarios as any).floorCases],["ReuseCase",(scenarios as any).reuseCases]] as const){
    const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/"+def});
    expect(rows.length).toBeGreaterThan(0);
    for(const row of rows)expect(validate(row),def+" "+row.name+JSON.stringify(validate.errors)).toBe(true);
  }
});
