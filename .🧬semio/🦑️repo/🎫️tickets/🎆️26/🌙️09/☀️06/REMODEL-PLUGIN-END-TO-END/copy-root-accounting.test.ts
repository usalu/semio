import {expect,test} from "bun:test";
import Ajv from "ajv";
import rows from "./copy-root-accounting.json" with {type:"json"};
import schema from "./copy-root-accounting.schema.json" with {type:"json"};
test("copy root accounting corpus has the declared shape",()=>{expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);});
