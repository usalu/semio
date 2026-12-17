import Ajv from "ajv";
import { expect, test } from "bun:test";
import binaryen from "binaryen";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { demangleRustLegacyV1, functionNamesSidecarNameV1, functionNamesSidecarV1, isFunctionNamesSidecarV1, readFunctionNamesV1 } from "../🟦️.ts";

const oracle = join(dirname(fileURLToPath(import.meta.url)), "names-oracle.py");
const bytesOf = (hex: string) => Uint8Array.from(Buffer.from(hex, "hex"));

test("the fixture cases satisfy the sidecar schema and every fixture module is valid WebAssembly", () => {
  const validate = new Ajv({ strict: true }).addSchema(schema).compile({ $ref: `${schema.$id}#/definitions/Case` });
  for (const row of cases) { expect(validate(row), JSON.stringify(validate.errors)).toBe(true); expect(WebAssembly.validate(bytesOf(row.wasmHex)), row.name).toBe(true); }
});

test("the sidecar of every fixture module equals the recorded vector", () => {
  for (const row of cases) expect(JSON.parse(JSON.stringify(functionNamesSidecarV1(row.sidecar.core, bytesOf(row.wasmHex)))), row.name).toEqual(row.sidecar);
});

test("the independent Python oracle yields the same names and counts as the implementation", () => {
  for (const row of cases) {
    const run = spawnSync("python3", ["-I", oracle, "parse", row.wasmHex], { encoding: "utf8" });
    expect(run.status, run.stderr).toBe(0);
    const expected = JSON.parse(run.stdout), actual = functionNamesSidecarV1(row.sidecar.core, bytesOf(row.wasmHex));
    expect({ imported: actual.imported, functions: actual.functions, names: actual.names }, row.name).toEqual(expected);
  }
});

test("the third-party Binaryen reader agrees on the raw name of every named function", () => {
  for (const row of cases) {
    const bytes = bytesOf(row.wasmHex), read = readFunctionNamesV1(bytes), module = binaryen.readBinary(bytes);
    try {
      expect(module.getNumFunctions(), row.name).toBe(read.functions);
      for (const [index, name] of read.names) expect(binaryen.getFunctionInfo(module.getFunctionByIndex(index)).name, `${row.name}:${index}`).toBe(name);
    } finally { module.dispose(); }
  }
});

test("a module with no name section has no names and a truncated or foreign module is refused", () => {
  expect(readFunctionNamesV1(bytesOf(cases[0]!.wasmHex)).names.size).toBe(0);
  expect(() => readFunctionNamesV1(new Uint8Array([1, 2, 3]))).toThrow();
  expect(() => readFunctionNamesV1(bytesOf(cases[1]!.wasmHex).subarray(0, 40))).toThrow();
});

test("demangling leaves foreign symbols alone and strips only a trailing hash segment", () => {
  expect(demangleRustLegacyV1("memcpy")).toBe("memcpy");
  expect(demangleRustLegacyV1("_ZN4core3fmt5write17h0123456789abcdefE")).toBe("core::fmt::write");
  expect(demangleRustLegacyV1("_ZN4core3fmtE")).toBe("core::fmt");
  expect(demangleRustLegacyV1("_ZN4coreXE")).toBe("_ZN4coreXE");
  expect(demangleRustLegacyV1("_ZN99xE")).toBe("_ZN99xE");
});

test("the sidecar file name follows the core file and the policy recognises it", () => {
  const name = functionNamesSidecarNameV1("semio_hub_gis_component.core.wasm");
  expect(name).toBe("semio_hub_gis_component.core.wasm.names.json");
  expect(isFunctionNamesSidecarV1(name)).toBe(true);
  expect(isFunctionNamesSidecarV1("semio_hub_gis_component.core.wasm")).toBe(false);
  expect(schema.definitions.Policy.const.profiles.prototype).toEqual({ nameSection: "keep", sidecar: true });
});
