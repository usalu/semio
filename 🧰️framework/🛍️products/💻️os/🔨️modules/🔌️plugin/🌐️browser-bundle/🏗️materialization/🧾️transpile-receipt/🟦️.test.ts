import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { admitTranspileReceiptV1, selectedTranspileCoresV1, verifyPublishedCoresV1 } from "./🟦️.ts";

test("durable receipt binds stage observations and selected cores", () => {
  const receipt = admitTranspileReceiptV1(fixture);
  expect(selectedTranspileCoresV1(receipt)).toEqual([{ path: "example.core.wasm", sha256: fixture.optimized[0]!.observation.files[0]!.sha256, bytes: 9 }]);
  const local = structuredClone(fixture); local.profile = "prototype"; local.optimization = "omitted"; local.optimized = [];
  expect(selectedTranspileCoresV1(admitTranspileReceiptV1(local))[0]!.sha256).toBe(fixture.transpile.files[0]!.sha256);
  for (const change of [
    (x: any) => x.transpile.digest = "0".repeat(64),
    (x: any) => x.strippedComponentSha256 = x.rawComponentSha256,
    (x: any) => x.transpile.files.push(x.transpile.files[0]),
    (x: any) => x.optimized[0].observation.key.inputs.core = "0".repeat(64),
    (x: any) => x.optimized = [],
    (x: any) => x.optimized.push(x.optimized[0]),
    (x: any) => x.optimized[0].observation.files[0].path = "other.wasm",
  ]) { const invalid = structuredClone(fixture); change(invalid); expect(() => admitTranspileReceiptV1(invalid)).toThrow(); }
});

test("a release states whether optimization was applied or omitted", () => {
  const validate = new Ajv().compile({ ...schema, $ref: "#/definitions/Receipt" });
  for (const [optimization, rows, admitted] of [["applied", 1, true], ["applied", 0, false], ["omitted", 0, true], ["omitted", 1, false]] as const) {
    const receipt = structuredClone(fixture); receipt.optimization = optimization; receipt.optimized = receipt.optimized.slice(0, rows);
    expect(validate(receipt)).toBe(true);
    if (!admitted) { expect(() => admitTranspileReceiptV1(receipt)).toThrow(); continue; }
    expect(selectedTranspileCoresV1(admitTranspileReceiptV1(receipt))[0]!.sha256).toBe((rows ? fixture.optimized[0]!.observation : fixture.transpile).files[0]!.sha256);
  }
  for (const rows of [0, 1]) {
    const silent: any = structuredClone(fixture); delete silent.optimization; silent.optimized = silent.optimized.slice(0, rows);
    expect(validate(silent)).toBe(false);
    expect(() => admitTranspileReceiptV1(silent)).toThrow();
  }
  const local = structuredClone(fixture); local.profile = "prototype";
  expect(() => admitTranspileReceiptV1(local)).toThrow();
});

test("receipt schema agrees with independent validator", () => {
  const validate = new Ajv().compile({ ...schema, $ref: "#/definitions/Receipt" });
  expect(validate(fixture)).toBe(true);
  const invalid = structuredClone(fixture); (invalid as any).rawComponentSha256 = "invalid";
  expect(validate(invalid)).toBe(false);
  expect(() => admitTranspileReceiptV1(invalid)).toThrow();
});

test("published cores match the selected rows exactly", () => {
  const selected = selectedTranspileCoresV1(admitTranspileReceiptV1(fixture));
  expect(() => verifyPublishedCoresV1(fixture, selected)).not.toThrow();
  expect(() => verifyPublishedCoresV1(fixture, [])).toThrow();
  expect(() => verifyPublishedCoresV1(fixture, [...selected, ...selected])).toThrow();
  expect(() => verifyPublishedCoresV1(fixture, [{ ...selected[0]!, bytes: 10 }])).toThrow();
  expect(() => verifyPublishedCoresV1(fixture, [{ ...selected[0]!, sha256: "0".repeat(64) }])).toThrow();
});

test("an applied optimization identifies its Binaryen tool", async () => {
  const cases = (await import("./🧫️fixtures/optimizer-tools.json", { with: { type: "json" } })).default.cases;
  const { stageKeyDigestV1 } = await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🗃️stage-cache/🟦️.ts");
  const validate = new Ajv().compile({ ...schema, $ref: "#/definitions/Receipt" });
  for (const row of cases) {
    const receipt: any = structuredClone(fixture), observation = receipt.optimized[0].observation;
    observation.key.tools = row.tools;
    if (row.canonicalKey === false) expect(() => stageKeyDigestV1(observation.key)).toThrow();
    else observation.digest = stageKeyDigestV1(observation.key);
    expect(Boolean(validate(receipt))).toBe(row.valid);
    if (row.valid) expect(() => admitTranspileReceiptV1(receipt)).not.toThrow();
    else expect(() => admitTranspileReceiptV1(receipt)).toThrow();
  }
});
