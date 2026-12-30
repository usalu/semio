/** 🛂 Exercises the real Vite build entry's local-site custody before compilation and publication. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
import rows from "./xlsx-vite-custody.json";

const path = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts");
const file = ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.Latest, true);
const fn = file.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "buildViteArtifact");
assert(fn && ts.isFunctionDeclaration(fn) && fn.body);
const code = ts.transpileModule("async function buildViteArtifact(options) " + fn.body.getText(file) + "\nreturn buildViteArtifact;",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
const control = { signal: new AbortController().signal };
const check = () => undefined;
for (const row of rows) {
  const events: string[] = [];
  const store = { environment: {}, recheck: async () => {} };
  const require = { resolve: () => "/vite/package.json" };
  const ports = {
    requireIssuedResourceControlInvocationV1: check, requireIssuedResourceControlRefinementV1: check,
    readViteRuntimeChannelsV1: () => [], withoutViteRuntimeEnvironmentV1: () => ({}), createRequestedIssuedResourceControlV1: () => control,
    requireViteBuildIntentV1: check, createRequire: () => require, join: (...parts: string[]) => parts.join("/"), dirname: () => "/vite",
    withRepositoryCacheStoreV1: (_root: unknown, _partition: unknown, _invocation: unknown, _control: unknown, body: Function) => body({}, control),
    withViteStorageV1: (_root: unknown, _mode: unknown, _owner: unknown, _invocation: unknown, _control: unknown, body: Function) => body(store, { output: "/artifact" }, "/stage", control),
    withViteCompilerCapacityV1: (_options: unknown, body: Function) => { events.push("capacity"); return body({}, control); },
    withViteArtifactInputsV1: (_options: unknown, body: Function) => { events.push("inputs"); return body(control); },
    readFileSync: () => '{"version":"1"}', runtimeKeyV1: () => "bun", withCompilerState: (_options: unknown, body: Function) => body("/state", {}, control),
    acquireResourceLease: async () => ({ release: check }), readNativeStorageReservationPolicyV1: () => ({ leaseDirectory: "/leases" }),
    viteWriterResourceV1: () => "compiler", requireNativeStoragePathV1: check, readViteConfigLoaderV1: () => "native",
    buildModeEnvironment: () => ({}), viteRuntimeEnvironmentV1: () => ({}),
    runOwnedCommand: async () => { events.push("compile"); }, collectArtifactFiles: async () => new Map(),
    storageSchema: { definitions: { Protocol: { const: { maximumOutputFiles: 10, maximumOutputBytes: 100 } } } },
    withRepositoryArtifactDestinationV1: (_options: unknown, body: Function) => body({}),
    stageRepositoryArtifacts: async () => { events.push("publish"); }
  };
  const build = new Function(...Object.keys(ports), code)(...Object.values(ports));
  let proofs = 0;
  const additionalInputs = row.scenario === "standard" ? undefined :
    async (active: unknown, body: Function) => {
      events.push("borrow");
      if (row.scenario === "skipped") return;
      await body(active, async () => {
        events.push("proof");
        if (++proofs === 2 && row.scenario === "changed") throw Error("source changed");
      });
      events.push("return");
    };
  const run = build({ control, invocation: {}, root: "/workspace", workspace: "/workspace", mode: "release", config: "/vite.ts", additionalInputs });
  if (row.failure) await assert.rejects(run, new RegExp(row.failure));
  else assert.equal(await run, "/artifact");
  assert.deepEqual(events, row.events);
}
console.log("Vite preserves artifact custody through compilation and publication");
