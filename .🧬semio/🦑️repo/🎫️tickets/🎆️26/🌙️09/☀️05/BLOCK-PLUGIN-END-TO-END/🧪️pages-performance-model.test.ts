import { expect, test } from "bun:test";
import { assetKind, totals } from "./🧪️pages-performance-model.ts";
import { readFileSync } from "node:fs";
import ts from "typescript";

test("classifies only same-origin release asset URLs and totals transferred bytes", () => {
  const origin = "http://127.0.0.1:1234";
  expect(assetKind(origin, `${origin}/assets/app.mjs?v=1`)).toBe("js");
  expect(assetKind(origin, `${origin}/plugin.wasm.gz.bin`)).toBe("wasm");
  expect(assetKind(origin, `${origin}/mesh/model.glb`)).toBe("glb");
  expect(assetKind(origin, `${origin}/semio-parts/a.gzpart`)).toBe("packed");
  expect(assetKind(origin, "https://other.invalid/app.js")).toBeNull();
  expect(assetKind(origin, `${origin}/image.png`)).toBeNull();
  expect(totals([{ kind: "js", bytes: 42 }, { kind: "js", bytes: 0 }, { kind: "wasm", bytes: 91 }])).toEqual({ js: { requests: 2, encodedTransferBytes: 42 }, wasm: { requests: 1, encodedTransferBytes: 91 }, glb: { requests: 0, encodedTransferBytes: 0 }, packed: { requests: 0, encodedTransferBytes: 0 } });
});

test("the candidate Chrome scenario remains valid TypeScript", () => {
  const source = readFileSync(new URL("./🧪️pages-performance.ts", import.meta.url), "utf8");
  expect(ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext }, reportDiagnostics: true }).diagnostics ?? []).toEqual([]);
});
