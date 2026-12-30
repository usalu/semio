import {test,expect} from "bun:test";
import Ajv from "ajv";
import Decimal from "decimal.js";
import schema from "./ifc4x3-scalar-noop.schema.json";
import cases from "./ifc4x3-scalar-noop-cases.json";
import {editPropertyScalar} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/properties.ts";

test("schema and independent decimal equality match native scalar parsing",()=>{
  const validate=new Ajv().compile(schema); expect(validate(cases)).toBe(true);
  for(const item of cases){
    const prop={kind:item.kind as "integer"|"real",type:item.type};
    const locale=item.locale as "en"|"de";
    const first=editPropertyScalar(prop,item.first,locale),second=editPropertyScalar(prop,item.second,locale);
    expect(new Decimal(item.first.replace(",",".")).eq(new Decimal(item.second.replace(",",".")))).toBe(item.equal);
    expect(JSON.stringify(first,(_,v)=>typeof v==="bigint"?v.toString():v)===JSON.stringify(second,(_,v)=>typeof v==="bigint"?v.toString():v)).toBe(item.equal);
  }
});
