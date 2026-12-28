import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import ts from "typescript";
import { CargoLockRefusedV1, cargoLockMissingPathManifestV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🟦️.ts";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
const patch = readFileSync(new URL("./🗑️generated/📄️hub-preflight.patch", import.meta.url), "utf8");

function patched(path: string): string {
  const marker = `--- a/${path}\n+++ b/${path}\n`, section = patch.split(marker)[1]?.split("--- a/")[0];
  if (!section) throw new Error(`Missing patch for ${path}`);
  const original = readFileSync(path, "utf8").split("\n"), out: string[] = [];
  let at = 0;
  for (const chunk of section.split(/(?=^@@ )/mu)) {
    if (!chunk.startsWith("@@ ")) continue;
    const lines = chunk.split("\n"), header = /^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(lines.shift()!);
    if (!header) throw new Error("Invalid patch hunk");
    const start = Number(header[1]) - 1;
    out.push(...original.slice(at, start)); at = start;
    for (const line of lines) {
      if (!line) continue;
      const kind = line[0], body = line.slice(1);
      if (kind === " " || kind === "-") { if (original[at++] !== body) throw new Error("Patch context changed"); }
      if (kind === " " || kind === "+") out.push(body);
    }
  }
  out.push(...original.slice(at));
  return out.join("\n");
}

test("the guarded driver selects a complete, nonmemoized release scope and classifies Cargo's actual diagnostic", async () => {
  const source = patched(root), tree = ts.createSourceFile("driver.ts", source, ts.ScriptTarget.Latest, true);
  const fn = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "componentSnapshotLockSettlementV1");
  expect(fn).toBeDefined();
  const js = ts.transpileModule(fn!.getText(tree), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } }).outputText;
  let options: any, scoped = true;
  const construct = new Function("componentSnapshotPlanV1", "cargoWorkspaceForManifest", "componentSnapshotLockScopeV1", "settleSnapshotCargoLocksV1", "CargoLockRefusedV1", "cargoLockMissingPathManifestV1", `${js};return componentSnapshotLockSettlementV1;`)(
    () => ({}), () => ({ manifest: "🌎️hub/Cargo.toml" }), () => scoped ? ({ kind: "scoped", manifests: ["🌎️hub/Cargo.toml"] }) : ({ kind: "unscoped" }), async (input: unknown) => { options = input; return []; }, CargoLockRefusedV1, cargoLockMissingPathManifestV1,
  );
  await construct("/live", new Set(["block"]), "release", {}, [])(async () => "current")({ stage: "/cut", files: [], signal: new AbortController().signal });
  expect([options.memo, options.requireCompleteMembers, options.scope.unresolved]).toEqual([false, true, "refuse"]);
  const error = (stderr: string) => new CargoLockRefusedV1("en", null, { en: "refused", de: "refused" }, { version: 1, status: 101, signal: null, stdout: "", stderr, truncated: false });
  expect(options.refuse(error("failed to read `/cut/dispatch/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)"))).toBe(true);
  expect(options.refuse(error("no matching package named `comrak` found"))).toBe(false);
  expect(options.refuse(new Error("unrelated failure"))).toBe(false);
  expect(source.includes('snapshotLockScoped||mode==="release"')).toBe(true);
  scoped = false;
  await expect(construct("/live", new Set(["block"]), "release", {}, [])(async () => "current")({ stage: "/cut", files: [], signal: new AbortController().signal })).rejects.toThrow("scope required");
});

test("both proposed owner files remain syntactically valid TypeScript", () => {
  const settler = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
  for (const path of [root, settler]) {
    const result = ts.transpileModule(patched(path), { compilerOptions: { target: ts.ScriptTarget.ES2022 }, reportDiagnostics: true });
    expect(result.diagnostics ?? []).toEqual([]);
  }
});

test("the proposed settler rejects selected missing paths while retaining offline registry warnings", async () => {
  const path = "🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/🟦️.ts";
  const source = patched(path), tree = ts.createSourceFile("settler.ts", source, ts.ScriptTarget.Latest, true);
  const fn = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "settleSnapshotCargoLocksV1");
  expect(fn).toBeDefined();
  const js = ts.transpileModule(fn!.getText(tree).replace(/^export /u, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } }).outputText;
  const original = Buffer.from("version = 4\n"), hash = createHash("sha256").update(original).digest("hex");
  let broken: { directory: string; reason: string }[] = [];
  class IncompleteSnapshotMembersV1 extends Error {}
  const ports = {
    schema: { definitions: { Concurrency: { minimum: 1, maximum: 1 } } }, policy: { concurrency: 1, lockName: "Cargo.lock", manifestName: "Cargo.toml" },
    snapshotLockConcurrencyV1: () => 1, snapshotCargoInputV1: () => true, scopedSnapshotLockRootsV1: async () => ["hub"],
    snapshotLockRootsV1: () => ["hub"], resolveLanguageV1: () => ({ language: "en" }), CATALOG_LANGUAGES_V1: ["en", "de"],
    readFileSync: () => original, dirname, join, createHash, digestOf: () => hash, tolerantMembersV1: () => ({ faults: broken }),
    noteScriptProcessProgressV1: () => {}, say: (key: string, _language: string, values: { detail?: string }) => `${key}: ${values.detail ?? ""}`,
    CargoLockRefusedV1, IncompleteSnapshotMembersV1,
  };
  const settle = new Function(...Object.keys(ports), `${js};return settleSnapshotCargoLocksV1;`)(...Object.values(ports));
  const error = (stderr: string) => new CargoLockRefusedV1("en", null, { en: stderr, de: stderr }, { version: 1, status: 101, signal: null, stdout: "", stderr, truncated: false });
  const refusal = (error: unknown) => error instanceof CargoLockRefusedV1 && cargoLockMissingPathManifestV1(error.diagnostic.stderr + "\n" + error.diagnostic.stdout) !== null;
  const events: string[] = [], input = { stage: "/cut", files: ["hub/Cargo.lock", "hub/Cargo.toml"], signal: new AbortController().signal, language: "en", memo: false, requireCompleteMembers: true, refuse: refusal, scope: {}, onEvent: (line: string) => events.push(line) };
  await expect(settle({ ...input, ensure: async () => { throw error("failed to read `/cut/dispatch/Cargo.toml`\n\nCaused by:\n  No such file or directory (os error 2)"); } })).rejects.toThrow("refused:");
  await expect(settle({ ...input, ensure: async () => { throw error("no matching package named `comrak` found"); } })).resolves.toEqual([]);
  expect(events.some(line => line.includes("unsettled"))).toBe(true);
  await expect(settle({ ...input, protectedLocks: ["hub/Cargo.lock"], ensure: async () => "current" })).rejects.toThrow("protected from settlement");
  broken = [{ directory: "missing-member", reason: "missing" }];
  await expect(settle({ ...input, ensure: async () => "current" })).rejects.toThrow("missing-member");
});
