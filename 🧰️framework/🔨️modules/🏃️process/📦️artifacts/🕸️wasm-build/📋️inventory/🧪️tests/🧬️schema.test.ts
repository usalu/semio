import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("inventory fixture is accepted by an independent schema validator",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(validate(fixture)).toBe(true);
 expect(validate({...fixture,files:[{...fixture.files[0],name:"../escape"}]})).toBe(false);
});
