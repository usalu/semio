/** 🟦️ TypeScript subject of the lifecycle case: applies the lifecycle script and projects every outcome and refusal.
 * @see ./🥒️.feature */
import {defineTestAdapter} from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import {fixture,queried,runScenario} from "../🧰️support/🖥️host/🟦️.ts";

export default defineTestAdapter({
 implementation:"typescript",
 scenarios:{
  "lifecycle-outcomes":{subject:ctx=>{
   const {found,results,reader,now}=runScenario(fixture(uri=>ctx.inputBytes(uri)),"lifecycle",ctx.workDir);
   return {projection:{steps:results,queries:queried(found,reader,now)}};
  }},
 },
});
