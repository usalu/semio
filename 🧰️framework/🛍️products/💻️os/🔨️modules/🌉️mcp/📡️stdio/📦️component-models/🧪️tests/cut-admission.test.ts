import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import ts from "typescript";
import rows from "./🔣️cut-admission.json" with { type: "json" };

test("component admission checks each retained model against the held cut", async () => {
  const tree = ts.createSourceFile("models.ts", readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8"), ts.ScriptTarget.Latest, true);
  const declaration = tree.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "withMcpComponentEnvironmentV1");
  if (!declaration) throw Error("Component admission owner required");
  const code = ts.transpileModule(declaration.getText(tree).replace(/^export /u, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  for (const row of rows) {
    let held = row.handle === true, checks = 0, holders = 0;
    const control = { signal: new AbortController().signal, publish: async () => {} }, artifact = { path: "/model" }, digest = "a".repeat(64);
    const ports = {
      requireIssuedResourceControlInvocationV1: () => {}, policy: { environment: "MODELS" },
      readNativeCallerAuthorityV1: () => ({ sourceRoot: row.cut ? "/cut" : "/live", original: { buildMode: row.mode } }), sameCallerCheckoutV1: () => true,
      resolve, join, readFile: async () => "{}", readNativeCatalogV1: () => ({ plugins: [{ pluginId: "writer", cratePath: "writer" }] }),
      lstat: async () => ({ isDirectory: () => true }), repositoryCachePartitionDirectoryV1: () => "/products",
      withExistingCheckoutSnapshotV1: async (_w: unknown, _r: unknown, _s: unknown, body: () => Promise<unknown>) => { holders++; held = true; try { return await body(); } finally { held = false; } },
      requireHeldMcpCheckoutV1: () => { if (!held || !row.handle) throw Error("expired handle"); return { workspace: "/live", sourceRoot: "/cut", mode: row.mode }; },
      withRepositoryCacheStoreV1: async (_w: unknown, _n: unknown, _i: unknown, _p: unknown, body: (store: unknown, control: unknown) => Promise<unknown>) => body({ root: "/products", storage: {}, control }, control),
      readComponentModelIntentV1: (value: unknown) => value, resolveComponentModelRequestV1: async () => ({ path: "/model" }),
      withRepositoryArtifactGroupV1: async (_r: unknown, body: (value: unknown) => Promise<unknown>) => body({}),
      withRepositoryArtifactGroupTaskV1: async (_g: unknown, _i: unknown, body: (value: unknown) => Promise<unknown>) => body({ artifacts: [artifact], control }),
      readRetainedComponentModelV1: async () => ({ root: "/model", receipt: { sourceTreeDigest: digest }, recheck: async () => {} }),
      readArtifactBytesV1: async () => new TextEncoder().encode("{}"), modelSchema: { definitions: { Protocol: { const: { sources: "sources" } } } }, artifactsStorageSchema: { definitions: { Protocol: { const: { maximumOutputBytes: 1024 } } } },
      parseComponentSourcesV1: () => { if (row.provenance === "invalid") throw Error("invalid source evidence"); return { sourceTreeDigest: digest, rows: [["src", digest]] }; },
      assertComponentCheckoutProvenanceV1: async (root: string) => { expect(held).toBe(true); expect(root).toBe("/cut"); checks++; if (row.provenance === "changed") throw Error("source mismatch"); },
      mcpModelCopyStoreV1: () => ({ take: async () => undefined }), encodeMcpComponentModelManifestV1: JSON.stringify, process: { stderr: { write: () => {} } }, TextDecoder,
    };
    const run = new Function(...Object.keys(ports), code + ";return withMcpComponentEnvironmentV1;")(...Object.values(ports));
    await run("/live", {}, control, { SEMIO_PLUGIN_CATALOG: "/catalog" }, async (env: Record<string, string>) => {
      if (row.cut) expect(held).toBe(true);
      expect(JSON.parse(env.MODELS!).models).toHaveLength(row.models);
    }, row.handle ? {} : undefined);
    expect(holders).toBe(row.cut && !row.handle ? 1 : 0);
    expect(held).toBe(row.handle === true);
    expect(checks).toBe(row.cut && row.provenance !== "invalid" ? 1 : 0);
  }
});
