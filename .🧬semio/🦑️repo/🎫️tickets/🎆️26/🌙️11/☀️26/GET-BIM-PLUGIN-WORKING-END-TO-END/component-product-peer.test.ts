import { expect, test } from "bun:test";
import Ajv from "ajv";
import { COMPONENT_PRODUCT_POLICY_V1, describeComponentProductV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/♻️component-product/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/♻️component-product/🧬️schema/🔣️.json";

test("component product imports its policy and exposes localized lookup reasons", () => {
 const ajv = new Ajv();
 expect(ajv.validate({ ...schema, $ref: "#/definitions/Policy" }, COMPONENT_PRODUCT_POLICY_V1)).toBe(true);
 expect(describeComponentProductV1("en", "model", { hit: false, reason: "unknown" })).toContain("compiling, never stored");
 expect(describeComponentProductV1("de", "model", { hit: false, reason: "unknown" })).toContain("wird übersetzt");
});
