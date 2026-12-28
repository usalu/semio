import{expect,test}from"bun:test";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import schema from"../🧬️schema/🔣️.json";
import law from"./🔣️.json";
test("history field ceiling follows neutral boundaries",()=>{const validate=new Ajv({strict:false}).compile(schema.definitions.Policy);expect(validate(law.policy)).toBe(true);const db=new Database(":memory:");try{for(const row of law.cases)expect(Boolean((db.query("select ? <= ? as accepted").get(row.fields,law.policy.maximumFields)as{accepted:number}).accepted)).toBe(row.accepted);}finally{db.close();}});
