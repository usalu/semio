import {expect, test} from "bun:test";
import {promotionWaitVerdictV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts";
import vectors from "./promotion-vectors.json";

for(const vector of vectors)test(vector.name,()=>{
 expect(promotionWaitVerdictV1(vector)).toBe(vector.expected);
});
