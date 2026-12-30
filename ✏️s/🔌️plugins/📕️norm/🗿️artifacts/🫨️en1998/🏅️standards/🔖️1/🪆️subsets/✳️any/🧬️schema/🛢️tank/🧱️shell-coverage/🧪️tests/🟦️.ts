import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🔣️.schema.json" with {type:"json"};
import events from "../📜️events.schema.json" with {type:"json"};
import cases from "./🔣️events.json" with {type:"json"};
import limits from "./🚫️limits.json" with {type:"json"};
import {parseOpenTankShellAssessment} from "../../../🧬️mutations/🛢️open-tank-shell-assessment/🧬️schema/🟦️.ts";
import {parseDocumentTankShellSection} from "../../../🧬️mutations/🛢️document-tank-shell-section/🧬️schema/🟦️.ts";
import {parseRecordTankShellBasis} from "../../../🧬️mutations/🛢️record-tank-shell-basis/🧬️schema/🟦️.ts";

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

test("each kind of limit is refused by the authored contract and by the TypeScript reader",()=>{
 const ajv=new Ajv2020({strict:true});
 ajv.addSchema(schema);
 const validate=ajv.compile(events);
 const readers:Record<string,(wire:unknown)=>unknown>={open:parseOpenTankShellAssessment,document:parseDocumentTankShellSection,basis:parseRecordTankShellBasis};
 const admitted=(event:string,wire:unknown)=>{try{readers[event]!(wire);return true}catch{return false}};
 for(const {kind,event,path,refused,accepted} of limits.limits)for(const [values,expected] of [[refused,false],[accepted,true]] as const)for(const value of values){
  const wire=structuredClone(limits.events[event as keyof typeof limits.events]) as Record<string,unknown>;
  const owner=path.slice(0,-1).reduce((node,key)=>node[key] as Record<string,unknown>,wire);
  owner[path.at(-1)!]=value;
  const label=`${kind} ${event}.${path.join(".")}=${JSON.stringify(value)}`;
  expect(validate(wire),`contract: ${label}`).toBe(expected);
  expect(admitted(event,wire),`reader: ${label}`).toBe(expected);
 }
});
