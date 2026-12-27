import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️providers.schema.json";
import cases from "./🧫️providers.json";

test("native codec provider identity follows the portable owner contract", () => {
  const validate = new Ajv({ $data: true }).compile(schema);
  for (const { name, accepted, ...row } of cases) {
    const document = { schema: "semio.stdio.native-openable-catalog-provider/v1", ...row };
    const admitted = validate(document) && row.expectedPackageId === `semio:${row.expectedPluginId}` && row.providerId === `${row.expectedPluginId}/native-codecs/v1`;
    expect(admitted, name).toBe(accepted);
  }
});
