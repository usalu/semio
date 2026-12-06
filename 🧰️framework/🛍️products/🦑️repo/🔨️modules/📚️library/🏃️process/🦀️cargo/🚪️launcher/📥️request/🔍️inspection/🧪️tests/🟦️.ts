import {expect,test} from "bun:test";
import corpus from "./🔣️.json" with {type:"json"};
import {isolatedCargoInspectionArgumentsV1} from "../🟦️.ts";

for(const row of corpus.cases)test(row.name,()=>expect(isolatedCargoInspectionArgumentsV1(row.argv,{})).toBe(row.readonly));
