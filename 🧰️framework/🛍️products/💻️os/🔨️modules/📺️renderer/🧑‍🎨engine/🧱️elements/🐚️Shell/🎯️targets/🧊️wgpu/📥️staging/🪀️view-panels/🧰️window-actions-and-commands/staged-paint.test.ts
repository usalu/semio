import {expect,test} from "bun:test";
import Ajv from "ajv";
import cases from "./staged-paint.json";
import schema from "./staged-paint.schema.json";
test("staged pane selection neutral vectors",()=>{const valid=new Ajv().compile(schema);for(const row of cases)expect({id:row.id,valid:Boolean(valid(row))}).toEqual({id:row.id,valid:true});});
