import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import _ from "lodash";
const read=name=>JSON.parse(readFileSync(new URL(name,import.meta.url),"utf8"));
const fixture=read("./\u{1f9eb}\uFE0Fnatural-export-receipt.json"), schema=read("./\u{1f9ec}\uFE0Fnatural-export-receipt.schema.json");
const validate=new Ajv().compile(schema);assert(validate(fixture),JSON.stringify(validate.errors));
const invalid=structuredClone(fixture);delete invalid.owner.generation;assert.equal(validate(invalid),false);
for(const c of fixture.cases){let admitted=false,output=false,snapshot=false,acked=false,sink="pending",finished=false;const results=[];
 for(const event of c.events){const owned=_.isEqual(fixture.owner,event.handle);if(!owned){if(["observe","ack"].includes(event.op))results.push("foreign");continue;}
 switch(event.op){case "admit":admitted=true;break;case "admit-denied":break;case "output-paid":if(admitted)output=true;break;case "snapshot-paid":if(admitted)snapshot=true;break;case "observe":results.push(!admitted||acked?"unknown":output&&snapshot?"closed":"pending");break;case "ack":if(admitted&&output&&snapshot){acked=true;results.push("acknowledged");}else results.push("pending");break;case "sink-abort":sink="closed";break;case "sink-fail":sink="failed";break;case "finish":if(!finished&&admitted&&output&&snapshot&&sink==="closed")finished=true;results.push(finished?"finished":"unconfirmed");break;}
 }assert.deepEqual(results,c.expected,c.name);
}console.log("Validated "+fixture.cases.length+" owner and sink receipt traces and a rejected missing generation");
