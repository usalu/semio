import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("authored observation limits conform to an independent schema validator",()=>{
 const validator=new Ajv({strict:true}).compile(schema);
 expect(validator({version:1,maximumPaths:262144,maximumBytes:8388608})).toBe(true);
 expect(validator({version:1,maximumPaths:0,maximumBytes:8388608})).toBe(false);
});
