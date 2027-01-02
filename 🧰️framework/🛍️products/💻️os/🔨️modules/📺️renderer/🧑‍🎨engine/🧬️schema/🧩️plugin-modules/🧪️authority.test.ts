import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import schema from "./🔣️.json";
import fixture from "./🧪️authority.json";
import { admittedDescriptorDependenciesV1, assertDescriptorIdentityV1 } from "./🟦️.ts";

test("descriptor dependency admission agrees with the published schema", () => {
  const ajv = new Ajv2020({ strict: false });
  ajv.addSchema(schema);
  const validate = ajv.getSchema(schema.$id + "#/$defs/dependency")!;
  for (const row of fixture.cases) {
    expect(Boolean(validate(row.dependency))).toBe(row.valid);
    const admit = () => admittedDescriptorDependenciesV1({ dependencies: [row.dependency] });
    if (row.valid) expect(admit()).toHaveLength(1);
    else expect(admit).toThrow();
  }
  expect(() => assertDescriptorIdentityV1({ pluginId: "draw" }, "draw")).not.toThrow();
  expect(() => assertDescriptorIdentityV1({ pluginId: "other" }, "draw")).toThrow();
});
