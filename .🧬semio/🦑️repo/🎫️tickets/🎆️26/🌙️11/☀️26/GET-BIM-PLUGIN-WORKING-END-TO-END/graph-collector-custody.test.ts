import { test, expect } from "bun:test";
import { createRequire } from "node:module";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { evaluateExtractedFunctionV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { Database } from "bun:sqlite";
import { withCacheLedgerCustodyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/💾️cache/📋️ledger/🟦️.ts";
import vectors from "./graph-collector-custody.json" with { type: "json" };
import schema from "./graph-collector-custody-schema.json" with { type: "json" };

test("graph-only collector retains command custody without opening the diagnostic image", async () => {
  const Ajv = createRequire(import.meta.url)("ajv"), db = new Database(":memory:");
  try {
    expect(new Ajv({ strict: false }).validate(schema, vectors)).toBe(true);
    const query = db.query("select json_array_length(?) = 3 and json_extract(?, '$[0]') = 'cache' and json_extract(?, '$[1]') = 'gc' and json_extract(?, '$[2]') = '--area=graph-inference' skip");
    for (const row of vectors) {
      const args = JSON.stringify(row.args), oracle = query.get(args, args, args, args) as { skip: number };
      expect(row.diagnostics).toBe(!oracle.skip);
      const events: string[] = [], original = {}, control = {};
      const custody = async (root: string, parent: unknown, phase: unknown, body: (phase: unknown) => Promise<void>, options: { diagnostics: boolean }) => {
        expect([root, parent, phase]).toEqual(["/workspace", original, control]);
        events.push("leases-open");
        try { if (options.diagnostics) events.push("diagnostics-open"); await body(phase); }
        finally { events.push("leases-close"); }
      };
      await withCacheLedgerCustodyV1(row.args, "/workspace", original as never, control as never, async phase => { expect(phase).toBe(control); events.push("graph-body"); }, custody as never);
      expect(events).toEqual(row.diagnostics ? ["leases-open", "diagnostics-open", "graph-body", "leases-close"] : ["leases-open", "graph-body", "leases-close"]);
    }
  } finally { db.close(); }
});

test("the owned command wrapper keeps the lease while a busy diagnostics image is skipped", async () => {
  const ts = createRequire(import.meta.url)("typescript");
  const path = resolve(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/📥️context/🟦️.ts");
  const source = await readFile(path, "utf8"), tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  const statement = tree.statements.find((row: any) => ts.isFunctionDeclaration(row) && row.name?.text === "withRepositoryCommandDiagnosticsV1");
  expect(statement).toBeDefined();
  let imports = 0;
  const exact = statement.getText(tree).replace(/^export /u, "").replace(/import\("([^"]+)"\)/gu, (_all: string, path: string) => {
    imports++; return `mockImportsV1(${JSON.stringify(path.includes("🏪️store") ? "diagnostics" : path.includes("♻️reset") ? "partition" : "custody")})`;
  });
  expect(imports).toBe(3);
  const code = ts.transpileModule(exact, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).outputText.replace(/^export \{\};?\s*$/mu, "");
  const events: string[] = [], parent = {}, phase = {}, lease = { close: async () => { events.push("lease-close"); } };
  const wrapper = evaluateExtractedFunctionV1(code, "withRepositoryCommandDiagnosticsV1", {
    requireIssuedResourceControlInvocationV1: (c: unknown, p: unknown) => { expect([c, p]).toEqual([phase, parent]); },
    checkResourceLeaseControl: (c: unknown) => expect(c).toBe(phase),
    profilePhaseV1: (_name: string, body: () => unknown) => body(),
    mockImportsV1: async (kind: string) => kind === "partition" ? { openRepositoryCachePartitionV1: async (_root: string, id: string) => { expect(id).toBe("leases"); events.push("lease-open"); return lease; } } : kind === "custody" ? { withRepositoryCommandCustodyV1: async (_root: string, held: unknown, body: () => Promise<void>) => { expect(held).toBe(lease); events.push("custody-open"); try { await body(); } finally { events.push("custody-close"); } } } : { withRepositoryCacheStoreV1: async () => { events.push("diagnostics-open"); throw Error("busy diagnostics"); } },
  });
  await withCacheLedgerCustodyV1(["cache", "gc", "--area=graph-inference"], "/workspace", parent as never, phase as never, async () => { events.push("graph-body"); }, wrapper);
  expect(events).toEqual(["lease-open", "custody-open", "graph-body", "custody-close", "lease-close"]);
  events.length = 0;
  await expect(withCacheLedgerCustodyV1(["cache", "gc", "--area=cargo-store"], "/workspace", parent as never, phase as never, async () => {}, wrapper)).rejects.toThrow("busy diagnostics");
  expect(events).toEqual(["lease-open", "custody-open", "diagnostics-open", "custody-close", "lease-close"]);
});
