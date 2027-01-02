import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "./staged-metadata.schema.json";
import rows from "./staged-metadata.json";
import {STAGED_FORM_STATUS_EXTENSION} from "@semio-tech/framework/manifest/staging";
test("nonvisual metadata neutral vectors use the shared reserved extension",()=>{
 const valid=new Ajv().compile(schema);expect(STAGED_FORM_STATUS_EXTENSION).toBe(schema.properties.extension.const);
 for(const row of rows)expect({id:row.id,hidden:Boolean(valid(row))}).toEqual({id:row.id,hidden:row.hidden});
});
