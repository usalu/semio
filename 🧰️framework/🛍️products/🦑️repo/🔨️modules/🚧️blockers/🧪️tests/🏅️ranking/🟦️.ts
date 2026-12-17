/** 🟦️ TypeScript subject of the ranking case: applies the ranking script and projects every list query.
 * @see ./🥒️.feature */
import {defineTestAdapter} from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import {allRows,fixture,queried,runScenario} from "../🧰️support/🖥️host/🟦️.ts";

export default defineTestAdapter({
 implementation:"typescript",
 scenarios:{
  "list-is-ranked":{subject:ctx=>{
   const {found,results,reader,now}=runScenario(fixture(uri=>ctx.inputBytes(uri)),"ranking",ctx.workDir);
   return {projection:{steps:results,rows:allRows(reader,now),queries:queried(found,reader,now)}};
  }},
 },
});
