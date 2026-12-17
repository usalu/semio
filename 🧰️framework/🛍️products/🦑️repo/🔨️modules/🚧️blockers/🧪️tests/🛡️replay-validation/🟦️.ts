/** 🟦️ TypeScript subject of the replay validation case: applies the replay script, whose hand-appended lines are partly invalid, and projects every step answer, the rows and the warnings the replay raised.
 * @see ./🥒️.feature */
import {defineTestAdapter} from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import {located} from "../🧰️support/🔬️steps/🟦️.ts";
import {allRows,fixture,runScenario} from "../🧰️support/🖥️host/🟦️.ts";

export default defineTestAdapter({
 implementation:"typescript",
 scenarios:{
  "invalid-lines-become-warnings":{subject:ctx=>{
   const {results,reader,now}=runScenario(fixture(uri=>ctx.inputBytes(uri)),"replay",ctx.workDir);
   return {projection:{steps:results,rows:allRows(reader,now),warnings:located(reader.warnings())}};
  }},
 },
});
