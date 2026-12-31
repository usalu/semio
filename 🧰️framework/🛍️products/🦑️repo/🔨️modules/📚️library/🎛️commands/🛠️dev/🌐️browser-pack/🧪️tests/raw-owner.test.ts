import Ajv from "ajv";
import { expect, test } from "bun:test";
import products from "./raw-products.json" with { type: "json" };
import schema from "../🧬️raw/🔣️.json" with { type: "json" };
import { rawBrowserExportOwnerV1 } from "../🧬️raw/🟦️.ts";

const manifest = {
  schema: "semio.browser-raw-export.v1",
  source: "source",
  output: "output",
  files: [{ path: "index.html", size: 0, sha256: "0".repeat(64) }],
};

test("raw browser export matches the exact registered product and Vite owner", () => {
  const match = new Ajv({ strict: true }).compile(schema);
  for (const { product, owner, accepted } of products) {
    expect(rawBrowserExportOwnerV1(product) === owner).toBe(accepted);
    expect(match({ ...manifest, product, owner })).toBe(accepted);
  }
  expect(rawBrowserExportOwnerV1("constructor")).toBeUndefined();
});
