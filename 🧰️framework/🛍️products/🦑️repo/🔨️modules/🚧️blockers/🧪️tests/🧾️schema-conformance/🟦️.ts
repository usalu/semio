/** 🟦️ TypeScript subject of the schema conformance case: replays the events every scenario wrote and projects them with the rows and the payload acceptance of the schema cases.
 * @see ./🥒️.feature */
import {defineTestAdapter} from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import {BLOCKER_CONFIRM,BLOCKER_REPORT,BLOCKER_RESOLVE,BLOCKER_TRIAGE,judge,decode} from "../../🟦️.ts";
import {allRows,eventsByOrigin,fixture,runScenario} from "../🧰️support/🖥️host/🟦️.ts";

const KINDS:Record<string,string>={ReportPayload:BLOCKER_REPORT,ConfirmPayload:BLOCKER_CONFIRM,TriagePayload:BLOCKER_TRIAGE};

export default defineTestAdapter({
 implementation:"typescript",
 scenarios:{
  "events-and-rows-conform":{subject:ctx=>{
   const spec=fixture(uri=>ctx.inputBytes(uri));
   return {projection:{scenarios:["dedupe","ranking","lifecycle","replay"].map(id=>{const {reader,now}=runScenario(spec,id,ctx.workDir);return {id,events:eventsByOrigin(reader),rows:allRows(reader,now)};})}};
  }},
  "payload-cases-are-judged-alike":{subject:ctx=>({projection:{cases:fixture(uri=>ctx.inputBytes(uri)).schemaCases.map((item:{def:string;value:unknown})=>({def:item.def,accepted:judge(()=>decode(KINDS[item.def]??BLOCKER_RESOLVE,item.value)).ok}))}})},
 },
});
