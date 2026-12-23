/** 📌️ The neutral marked-waiter cases against the TypeScript top-mark projection, the oracle of the native `same_waiter`.
 * @see ./marked-waiter.json */
import {expect,test} from "bun:test";
import {isDeepStrictEqual} from "node:util";
import {applyHostTopMarksV1} from "../../../📏️decision/🟦️.ts";
import cases from "./marked-waiter.json";

test.each(cases)("$name",({original,projected,same})=>{
 const [marked]=applyHostTopMarksV1([original as never],[original.request.id]);
 expect(isDeepStrictEqual(projected,original)||isDeepStrictEqual(projected,marked)).toBe(same);
});
