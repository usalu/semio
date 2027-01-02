import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./staged-pane-scope.schema.json";
import cases from "./staged-pane-scope.json";
test("staged pane scope neutral vectors",()=>{const validate=new Ajv().compile(schema);for(const row of cases)expect({id:row.id,admitted:Boolean(validate(row))}).toEqual({id:row.id,admitted:row.admitted});});
