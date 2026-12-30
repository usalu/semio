import Ajv from "ajv";
import {expect,test} from "bun:test";
import owner from "../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧬️schema/🔣️.json";
import law from "./declined-turns.json";
import schema from "./declined-turns.schema.json";

test("DIN fails exactly at the schema-owned number of declined starts",()=>{
 expect(new Ajv().compile(schema)(law)).toBe(true);
 const maximum=owner.$defs.RetainedCommandDeclinedTurns.properties.maximumDeclinedTurns.const;
 expect(law.cases.map(row=>row.refusedQuotes)).toEqual([maximum-1,maximum]);
 for(const row of law.cases)expect(row.faultCode).toBe(row.refusedQuotes<maximum?null:"interactive-job.command-work-deadline");
});
