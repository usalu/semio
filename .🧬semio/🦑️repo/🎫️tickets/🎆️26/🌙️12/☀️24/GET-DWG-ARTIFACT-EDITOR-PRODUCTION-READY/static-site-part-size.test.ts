import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./static-site-part-size.json";
import { staticSitePartSizeV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📐️policy/🟦️.ts";

test("site part sizes match the independent schema", () => {
  const validate = new Ajv().compile({ type: "integer", minimum: 1, maximum: 20971520 });
  for (const row of cases) {
    expect(validate(row.bytes)).toBe(row.valid);
    expect(staticSitePartSizeV1(row.bytes)).toBe(row.valid);
  }
  expect(staticSitePartSizeV1(NaN)).toBe(false);
  expect(staticSitePartSizeV1(Infinity)).toBe(false);
});
