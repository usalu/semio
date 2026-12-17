import {expect, test} from "bun:test";
import {sealedPolicyV1} from "../../../../🟦️.ts";
import {stageParallelV1} from "../🟦️.ts";
import cases from "./🔣️.json" with {type:"json"};

for (const row of cases) {
 test(row.name,()=>expect(stageParallelV1(sealedPolicyV1,row)).toBe(row.workers));
}
