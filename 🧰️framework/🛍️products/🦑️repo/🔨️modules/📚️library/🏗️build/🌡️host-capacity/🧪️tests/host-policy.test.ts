import Ajv from "ajv";
import {expect, test} from "bun:test";
import {readHostCapacityPolicyV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import schema from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};
import build from "../../🔣️policy.json" with {type:"json"};
import cases from "./host-policy.json" with {type:"json"};

const validator = new Ajv({strict: false});
validator.addSchema(schema);
const valid = validator.compile({$ref: schema.$id + "#/definitions/Policy"});

for (const row of cases) test(row.name, () => {
 const policy: Record<string, unknown> = {...build.hostCapacity, ...row.add};
 for (const key of row.remove) delete policy[key];
 if (row.accepted) expect(readHostCapacityPolicyV1(policy)).toEqual(policy);
 else expect(() => readHostCapacityPolicyV1(policy)).toThrow(row.path);
 expect(valid(policy)).toBe(row.accepted);
});
