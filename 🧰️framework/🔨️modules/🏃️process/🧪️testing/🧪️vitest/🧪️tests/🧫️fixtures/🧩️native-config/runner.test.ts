import {expect,test} from "vitest";
import {configValue} from "@native-config-value";
import vector from "./🔣️.json";

test("native config transforms a transitive parameter property and resolves aliases",()=>{
 expect(configValue.value).toBe(vector.expected);
});
