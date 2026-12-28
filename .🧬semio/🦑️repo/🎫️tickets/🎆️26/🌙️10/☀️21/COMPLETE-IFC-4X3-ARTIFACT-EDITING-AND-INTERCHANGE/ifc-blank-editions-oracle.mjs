import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";

const expected = JSON.parse(await readFile(new URL("./ifc-blank-editions.json", import.meta.url), "utf8"));
const { IfcAPI, FILE_NAME } = createRequire(resolve(process.argv[2], "package.json"))("web-ifc");
const api = new IfcAPI();
await api.Init();
try {
  for (const { schema } of expected.editions) {
    const bytes = await readFile(new URL("./🗑️generated/ifc-blank-" + schema + ".ifc", import.meta.url));
    const model = api.OpenModel(bytes);
    assert.equal(api.GetModelSchema(model), schema);
    assert.equal(api.GetAllLines(model).size(), 0);
    assert.equal(api.GetHeaderLine(model, FILE_NAME).arguments[0].value, expected.name);
    console.log(JSON.stringify({ schema, records: 0, bytes: bytes.length }));
    api.CloseModel(model);
  }
} finally {
  api.Dispose();
}
