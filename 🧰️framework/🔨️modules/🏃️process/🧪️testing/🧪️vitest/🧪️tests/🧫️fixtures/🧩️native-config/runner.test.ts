import {expect,test} from "vitest";
// @ts-expect-error resolved by the vitest alias of config.ts, not by the type checker
import {configValue} from "@native-config-value";
import vector from "./🔣️.json";

test("native config transforms a transitive parameter property and resolves aliases",()=>{
 expect(configValue.value).toBe(vector.expected);
});
