/** 🟦️ TypeScript subject of the table language case: renders every query of the table script in its language.
 * @see ./🥒️.feature */
import {defineTestAdapter} from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import {table} from "../../🟦️.ts";
import {fixture,runScenario} from "../🧰️support/🖥️host/🟦️.ts";
import {listQuery} from "../🧰️support/🔬️steps/🟦️.ts";

export default defineTestAdapter({
 implementation:"typescript",
 scenarios:{
  "table-has-one-header-in-one-language":{subject:ctx=>{
   const spec=fixture(uri=>ctx.inputBytes(uri)),{reader,now}=runScenario(spec,"ranking",ctx.workDir);
   return {projection:{tables:spec.tables.map((item:any)=>{const lines=table(reader.list(listQuery(item.query),now).blockers,item.language);return lines===undefined?{refused:true}:{lines};})}};
  }},
 },
});
