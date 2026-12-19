/** 🛑️ Contract: a row of a newer ledger format means this executable is outdated; the typed error `binaryOutdated` names both formats and the installed generation in English and German, so a waiter stops instead of counting a foreign row forever.
 * @see ../../🎫️gate/🟦️.ts */
import {expect,test} from "bun:test";
import {hostCapacityErrorV1} from "../../📏️decision/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";

test("the outdated binary error is typed and bilingual",()=>{
 const values={operation:"cargo",format:11,current:10,command:"repo run repo-mcp:install"};
 for(const language of ["en","de"] as const){
  const error=hostCapacityErrorV1("binaryOutdated",values,{SEMIO_LANGUAGE:language});
  expect(error.message).toContain("11");expect(error.message).toContain("10");expect(error.message).toContain("repo run repo-mcp:install");
 }
 expect(schema.definitions.Protocol.const.grantFormat).toBe(10);
});
