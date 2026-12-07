import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileSha256, layoutPublicationSources, verifyLayoutPublication } from "./layout-publication-proof.mjs";

const hash = (value: string) => createHash("sha256").update(value).digest("hex");

test("the browser proof binds a chosen source snapshot and its actual guest files", () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const temp = mkdtempSync(join(generated, "publication-proof-"));
  const moduleRoot = join(temp, "module");
  const snapshot = join(temp, "snapshot");
  const live = join(temp, "live");
  const put = (root: string, name: string, content: string) => {
    const path = join(root, name);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, content);
  };
  try {
    const receipt = JSON.stringify({ pluginId: "layout", profile: "prototype", sourceTreeDigest: "sealed-tree", wasmSha256: "raw-wasm", semanticDescriptorSha256: "descriptor" });
    put(moduleRoot, "🧾️receipt.json", receipt);
    const rows = layoutPublicationSources("ownership").map((name: string) => {
      put(snapshot, name, "sealed " + name);
      put(live, name, "edited " + name);
      return [name, hash("sealed " + name)];
    });
    put(moduleRoot, "🧾️sources.json", JSON.stringify({ sourceTreeDigest: "sealed-tree", rows }));
    put(moduleRoot, "🧾️transpile.json", JSON.stringify({ componentReceiptSha256: hash(receipt), rawComponentSha256: "raw-wasm", transpile: { files: [{ path: "core.wasm", sha256: hash("core") }] } }));
    put(moduleRoot, "core.wasm", "core");
    expect(fileSha256(join(moduleRoot, "core.wasm"), Buffer.alloc(3))).toBe(hash("core"));
    put(moduleRoot, "🔣️.json", "{}");
    put(moduleRoot, "🌉️bridge.js", "bridge");
    const result = verifyLayoutPublication(moduleRoot, snapshot, "ownership");
    expect(result.verifiedSources).toBe(rows.length);
    expect(result.files["core.wasm"]).toBe(hash("core"));
    expect(() => verifyLayoutPublication(moduleRoot, live, "ownership")).toThrow("compiled source");
    expect(() => verifyLayoutPublication(moduleRoot, snapshot, "current")).toThrow("compiled source");
    put(moduleRoot, "core.wasm", "different");
    expect(() => verifyLayoutPublication(moduleRoot, snapshot, "ownership")).toThrow("published core");
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
});
