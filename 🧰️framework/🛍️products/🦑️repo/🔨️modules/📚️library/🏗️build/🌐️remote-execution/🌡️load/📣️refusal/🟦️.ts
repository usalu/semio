import schema from "./🔣️.json" with {type:"json"};
import type {ReportRequest} from "../../../../../🚧️blockers/🟦️.ts";

/** 🔎️ The optional fields of a load report that a scheduler of an older code does not know (`need.ledger`, `need.withheld`, `gateWhy`): the ones this report carries, in a fixed order. Pure. */
export function remoteExecutionOptionalFieldsV1(report:Readonly<{need?:Readonly<{ledger?:unknown;withheld?:unknown}>;gateWhy?:unknown}>):readonly string[]{
 return[...report.need?.ledger===undefined?[]:["need.ledger"],...report.need?.withheld===undefined?[]:["need.withheld"],...report.gateWhy===undefined?[]:["gateWhy"]].slice(0,schema.maximumFields);
}

const fill=(text:string,values:Readonly<Record<string,string>>):string=>text.replace(/\{(\w+)\}/gu,(_,key:string)=>values[key]??"?");

/** 🚨️ Whether the answer of a scheduler to a load report is a refusal of its shape (`statuses` of the schema), the one answer that the landing order has to prevent and that must never pass silently. */
export const remoteExecutionReportRefusedV1=(status:number):boolean=>(schema.statuses as readonly number[]).includes(status);

/** 📣️ The blocker a worker reports when the scheduler refuses its load report: bilingual summary, detail and suggestion, naming the fields, the scheduler, the status and the landing order that avoids it. Pure.
 * @see ./🔣️.json */
export function remoteExecutionRefusedReportRequestV1(input:Readonly<{origin:string;scheduler:string;status:number;fields:readonly string[]}>):ReportRequest&{area:string;evidence:string[]}{
 const values={origin:input.origin,scheduler:input.scheduler,status:String(input.status),fields:input.fields.length===0?"the report":input.fields.join(", ")},both=(name:"summary"|"detail"|"suggestion"):string=>`${fill(schema.texts[name].en,values)} / ${fill(schema.texts[name].de,values)}`;
 return {agent:schema.agent,summary:fill(schema.texts.summary.en,values),detail:both("detail"),category:schema.category,severity:schema.severity,area:schema.area,suggestion:{summary:both("suggestion"),kind:schema.suggestionKind,scope:schema.scope},evidence:[`${input.scheduler}/v1/fleet/load`]};
}

/** 🗣️ The line a worker says to its own log when it reports the refusal. */
export const remoteExecutionRefusedReportLineV1=(input:Readonly<{status:number;fields:readonly string[]}>):string=>{
 const values={status:String(input.status),fields:input.fields.length===0?"the report":input.fields.join(", ")};
 return `${fill(schema.texts.say.en,values)} / ${fill(schema.texts.say.de,values)}`;
};
