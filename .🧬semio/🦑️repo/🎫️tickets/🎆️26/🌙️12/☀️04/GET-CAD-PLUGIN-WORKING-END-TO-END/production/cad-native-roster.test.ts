import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "./cad-native-roster.schema.json" with { type: "json" };
import components from "./cad-release-components.json" with { type: "json" };
import { createCadNativeRosterV1 } from "./collect-cad-native-roster.ts";

const digest = "d".repeat(64);
const ids = Object.keys(components);
type Component = typeof components[keyof typeof components];
const row = (pluginId: string, component: Component) => {
  const name = component.package.replaceAll("-", "_");
  return { pluginId, lockSha256: "1".repeat(64), componentReceiptSha256: "2".repeat(64),
    rawComponentSha256: "3".repeat(64), cores: [
      { path: name + ".core3.wasm", bytes: 42, sha256: "4".repeat(64) },
      { path: name + ".core.wasm", bytes: 2048, sha256: "5".repeat(64) },
    ] };
};
const rows = Object.entries(components).map(([id, component]) => row(id, component));
test("the roster contains the exact five components in product order and sorted core paths", () => {
  const result = createCadNativeRosterV1(digest, [...rows].reverse());
  expect(result.sourceCutSha256).toBe(digest);
  expect(result.version).toBe(1);
  expect(new Ajv({ strict: true }).validate(schema, result)).toBe(true);
  expect(result.components.map(value => value.pluginId)).toEqual(ids);
  expect(result.components[0]?.cores.map(value => value.path)).toEqual([
    "semio_hub_cad_component.core.wasm", "semio_hub_cad_component.core3.wasm",
  ]);
});
test("the roster refuses absent, foreign, duplicate, or changed component and core identity", () => {
  for (const amended of [
    rows.slice(1), [...rows, rows[0]!], [...rows.slice(1), { ...rows[0]!, pluginId: "foreign" }],
    [...rows.slice(1), { ...rows[0]!, rawComponentSha256: "bad" }],
    [...rows.slice(1), { ...rows[0]!, cores: [rows[0]!.cores[0]!] }],
    [...rows.slice(1), { ...rows[0]!, cores: [...rows[0]!.cores, rows[0]!.cores[0]!] }],
    [...rows.slice(1), { ...rows[0]!, cores: [...rows[0]!.cores, { ...rows[0]!.cores[0]!, path: "other.core.wasm" }] }],
    [...rows.slice(1), { ...rows[0]!, cores: [...rows[0]!.cores, { ...rows[0]!.cores[0]!, path: "semio_hub_cad_component.core8.wasm", bytes: 0 }] }],
  ]) expect(() => createCadNativeRosterV1(digest, amended)).toThrow();
  expect(() => createCadNativeRosterV1("broken", rows)).toThrow();
});