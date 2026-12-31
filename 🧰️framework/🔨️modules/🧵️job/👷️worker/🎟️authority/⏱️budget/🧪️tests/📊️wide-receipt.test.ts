import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./📊️wide-receipt.json";
import schema from "./📊️wide-receipt.schema.json";

test("wide worker receipt preserves a true 32-bit boundary crossing",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 const db=new Database(":memory:");try{const row=db.query("select ? + ? as total").get(fixture.priorCopiedBytes,fixture.turnCopiedBytes) as {total:number};expect(row.total).toBe(fixture.expectedCopiedBytes);expect(row.total).toBeGreaterThan(0xffffffff);}finally{db.close();}
});
