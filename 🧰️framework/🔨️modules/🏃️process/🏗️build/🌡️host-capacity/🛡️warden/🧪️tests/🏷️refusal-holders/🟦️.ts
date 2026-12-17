/** 🏷️ Pins how a refusal names the memory holders it does not own against the language-agnostic fixture.
 * @see ../../../🧬️schema/🔣️.json — `RefusalHolders` */
import {expect,test} from "bun:test";
import {formatHostWardenHoldersV1,type HostWardenOtherV1} from "../../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};

for(const row of fixture.cases)test(`refusal holders: ${row.id}`,()=>{
 expect(formatHostWardenHoldersV1(row.others===null?null:{others:row.others as HostWardenOtherV1[]})).toBe(row.expected);
});
