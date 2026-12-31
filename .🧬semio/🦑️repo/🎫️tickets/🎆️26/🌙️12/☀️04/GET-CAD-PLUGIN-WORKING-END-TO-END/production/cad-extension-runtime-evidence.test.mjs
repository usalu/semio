import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { gunzipSync, gzipSync } from "node:zlib";
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { cadExtensionActivationRoutes, proveCadExtensionFactory, reportCadExtensionRuntime } from "./cad-extension-runtime-evidence.mjs";
import fixture from "./fixtures/extension-activation-responses.json";
import guestProofSchema from "./fixtures/extension-factory-proof.schema.json";

const generated = resolve(import.meta.dirname, "../🗑️generated");
mkdirSync(generated, { recursive: true });

test("validates the neutral factory proof cases", () => {
  expect(new Ajv({ strict: true }).validate(guestProofSchema, fixture.guestProof)).toBe(true);
});

test("records exact released module responses independently of later manual probes", () => {
  const { origin, release, extension, automatic, probes } = fixture;
  const responses = [...automatic];
  const beforeProbes = cadExtensionActivationRoutes(responses, origin, release, extension);
  responses.push(...probes);
  const withProbes = cadExtensionActivationRoutes(responses, origin, release, extension);
  expect(beforeProbes.map(path => path.split("/").at(-1))).toEqual(fixture.expectedAutomaticFiles);
  expect(withProbes.map(path => path.split("/").at(-1))).toEqual(fixture.expectedFilesWithProbes);
});

test.each(fixture.guestProof)("proves factory and descriptor custody for $id", async row => {
  const directory = mkdtempSync(join(generated, "eg-"));
  try {
    writeFileSync(join(directory, "🌉️bridge.js"), "export function createActorApi() {}");
    writeFileSync(join(directory, "🟨️.js"), "export function createActorHost(id, generation) { return { id, generation }; }");
    const raw = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
    const gzip = gzipSync(raw);
    expect(WebAssembly.validate(gunzipSync(gzip))).toBe(true);
    const core = row.encoding ? "factory.core.wasm.gz.bin" : "factory.core.wasm";
    const bytes = row.encoding === "truncated" ? gzip.subarray(0, -4) : row.encoding ? gzip : raw;
    if (row.encoding !== "missing") writeFileSync(join(directory, core), bytes);
    writeFileSync(join(directory, "🛂️.descriptor.semio"), Uint8Array.from(row.pack));
    writeFileSync(join(directory, "factory.js"), `
      export const wasiImports = {};
      export async function instantiate(compile, imports) {
        if (!(await compile(${JSON.stringify(core)}) instanceof WebAssembly.Module)) throw Error("missing core");
        if (imports["./🟨️.js"].generation !== 1n) throw Error("missing host");
        let budgetStaged = false;
        return {
          reactor: {
            stageActorContextBudget(input) { budgetStaged = input.input.operation === 1n; },
            channelVersion() { return ${row.factoryChannel}; },
          },
          describe: {
            describe() {
              if (!budgetStaged) throw Error("missing budget");
              return Uint8Array.from(${JSON.stringify(row.descriptor)});
            },
          },
        };
      }`);
    const proof = proveCadExtensionFactory({ moduleUrl: pathToFileURL(join(directory, "factory.js")).href, channel: row.channel });
    if (row.result === "accepted") expect(await proof).toEqual({channel: row.channel, descriptorBytes: row.pack.length});
    else await expect(proof).rejects.toThrow(row.result);
  } finally { rmSync(directory, { recursive: true, force: true }); }
});

test.each(fixture.runtimeDiagnostics)("reports runtime diagnostics before returning for $id", row => {
  const printed = [];
  const report = () => reportCadExtensionRuntime({release: fixture.release}, row.errors, row.strict, output => printed.push(output));
  if (row.accepted) expect(report).not.toThrow();
  else expect(report).toThrow(/CAD extension runtime reported/);
  expect(printed).toHaveLength(1);
  expect(JSON.parse(printed[0])).toEqual({
    release: fixture.release, errorCount: row.errors.length, errors: row.errors.slice(0, 20),
  });
});
