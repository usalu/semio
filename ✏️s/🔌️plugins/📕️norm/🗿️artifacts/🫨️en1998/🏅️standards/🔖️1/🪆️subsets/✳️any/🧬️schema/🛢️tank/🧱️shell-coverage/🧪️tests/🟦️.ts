import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🔣️.schema.json" with {type:"json"};
import events from "../📜️events.schema.json" with {type:"json"};
import cases from "./🔣️events.json" with {type:"json"};

test("tank shell evidence events satisfy the authored contract",()=>{
 const ajv=new Ajv2020({strict:true});
 ajv.addSchema(schema);
 const validate=ajv.compile(events);
 for(const row of cases)for(const event of row.events)expect(validate(event),`${row.id}: ${ajv.errorsText(validate.errors)}`).toBe(true);
 const open=structuredClone(cases.find(row=>row.id==="empty-open")!.events[0]!) as unknown as {assessment:{sections:unknown[]}};
 const documented=cases.find(row=>row.id==="document-two")!.events[1] as unknown as {section:unknown};
 open.assessment.sections.push(documented.section);
 expect(validate(open)).toBe(false);
 const basis=structuredClone(cases.find(row=>row.id==="record-basis")!.events[1]!) as unknown as {scope:string};
 basis.scope="unknown";
 expect(validate(basis)).toBe(false);
});
