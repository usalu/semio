/** 🏷️ Checks direct type inspection against the official IFC author's property records. */
import { expect,test } from "bun:test";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import cases from "./ifc-type-properties-cases.json";

const root = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const { parseIfc4x3Step } = await import(root + "/🚪️io/step.ts");
const { inspectScalarProperties } = await import(root + "/🧪️prototype/properties.ts");
const bytes = new Uint8Array(await Bun.file(root + "/🧪️fixtures/" + cases.fixture).arrayBuffer());

test("the selected IFC type exposes its own shared properties and native scalar values", async () => {
  const snapshot = await parseIfc4x3Step(new TextDecoder().decode(bytes));
  const rows = await inspectScalarProperties(snapshot, BigInt(cases.typeOwner), {});
  const web = createRequire(import.meta.url)("./🗑️generated/web-ifc-proof/web-ifc-api-node.js");
  const api = new web.IfcAPI();
  await api.Init();
  const model = api.OpenModel(bytes);
  try {
    const type = api.GetLine(model, cases.typeOwner);
    expect(type.HasPropertySets.map((x: {value:number}) => x.value)).toContain(cases.setId);
    for (const match of cases.cases[0]!.rows) {
      const row = rows.find((x: {id:bigint}) => x.id === BigInt(match.id));
      const record = api.GetLine(model, match.id);
      expect(row).toMatchObject({
        setId: BigInt(cases.setId), name: record.Name.value, type: record.NominalValue.name,
        value: match.value, typeOwner: BigInt(cases.typeOwner), shared: true,
      });
    }
  } finally {
    api.CloseModel(model);
  }
});
