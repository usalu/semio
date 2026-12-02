import { describe, expect, it } from "bun:test";
import { selectObservation } from "./wgpu-provenance-capture";

const h = "a".repeat(64), output = "/products/wasm";
const file = (path: string) => ({ path, sha256: h });
const raw = file("/lane/raw.wasm"), owner = file("/source/compiler.ts");
const outputs = [file(`${output}/renderer.js`), file(`${output}/renderer_bg.wasm`)];
const receipt = { version: 1, kind: "wgpu-wasm", profile: "prototype", manifest: "/source/Cargo.toml", outputDirectory: output, builtAtMs: 100, observedAtMs: 110, owner, compiler: file("/lane/cargo.json"), raw, transformations: [{ kind: "wasm-bindgen", tool: { ...file("/tool/bindgen"), version: "wasm-bindgen 1" }, arguments: ["--target", "web"], input: raw, outputs: [file("/lane/b/renderer.js"), file("/lane/b/renderer_bg.wasm")] }], outputs };
const marker = { version: 1, owner: "wgpu-renderer:prototype", files: ["renderer.js", "renderer_bg.wasm"] };
const pick = (rows: unknown[], started = 99, publication = marker) => selectObservation(rows, started, output, owner.path, publication, () => h);

describe("WGPU capture selection", () => {
  it("accepts one current matching observation", () => expect(pick([receipt])).toEqual(receipt));
  it("refuses stale, ambiguous, wrong-owner and changed publications", () => {
    expect(() => pick([receipt], 101)).toThrow();
    expect(() => pick([receipt, receipt])).toThrow();
    expect(() => pick([{ ...receipt, owner: file("/other") }])).toThrow();
    expect(() => pick([receipt], 99, { ...marker, owner: "wgpu-renderer:release" })).toThrow();
    expect(() => selectObservation([receipt], 99, output, owner.path, marker, () => "b".repeat(64))).toThrow();
    expect(() => pick([{ ...receipt, profile: "release" }])).toThrow();
  });
});
