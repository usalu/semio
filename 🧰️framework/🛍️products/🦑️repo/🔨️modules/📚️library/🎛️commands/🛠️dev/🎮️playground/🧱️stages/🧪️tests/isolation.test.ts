import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import { SCRIPT_PROCESS_INVOCATION_ENV } from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import cases from "./🧫️fixtures/isolation.json" with { type: "json" };
import { ownGrantEnvironmentV1, playgroundStageGrantMegabytesV1, readPlaygroundStageResultV1, runPlaygroundStageV1 } from "../🟦️.ts";

const workspace = resolve(import.meta.dirname, "../../../../../../../../../..");
const oracle = new Ajv({ strict: false, allErrors: true });
const withFile = (value: unknown, run: (file: string) => void) => {
  const directory = mkdtempSync(join(tmpdir(), "semio-stage-test-")), file = join(directory, "result.json");
  try { writeFileSync(file, typeof value === "string" ? value : JSON.stringify(value)); run(file); } finally { rmSync(directory, { recursive: true, force: true }); }
};

test("the closed request schema agrees with an independent Ajv validation on every vector", () => {
  const ajv = oracle.compile(schema.definitions.Request);
  for (const row of cases.requests) {
    expect(validateJsonSchemaSubset(schema.definitions.Request, row.request).length === 0, row.id).toBe(row.valid);
    expect(ajv(row.request), row.id).toBe(row.valid);
  }
});

test("the closed result schema and the result reader agree with Ajv on every vector", () => {
  const ajv = oracle.compile(schema.definitions.Result);
  for (const row of cases.results) {
    const independent = ajv(row.result) && (row.result as { stage?: string }).stage === row.stage;
    expect(independent, row.id).toBe(row.valid);
    withFile(row.result, file => {
      if (row.valid) {
        const { version: _version, stage: _stage, ...expected } = row.result as Record<string, unknown>;
        expect(readPlaygroundStageResultV1(row.stage as "catalog", file), row.id).toEqual(expected);
      } else expect(() => readPlaygroundStageResultV1(row.stage as "catalog", file), row.id).toThrow();
    });
  }
});

test("the result reader refuses a missing, malformed and oversized file", () => {
  expect(() => readPlaygroundStageResultV1("catalog", join(tmpdir(), "semio-stage-absent", "result.json"))).toThrow();
  withFile("{not json", file => expect(() => readPlaygroundStageResultV1("catalog", file)).toThrow());
  withFile(JSON.stringify({ version: 1, stage: "catalog", root: "x".repeat(schema.definitions.Protocol.const.maximumBytes) }), file => expect(() => readPlaygroundStageResultV1("catalog", file)).toThrow());
});

test("the protocol names exactly the stages the request schema admits", () => {
  expect([...schema.definitions.Protocol.const.stages]).toEqual([...schema.definitions.Request.properties.stage.enum]);
  expect([...schema.definitions.Protocol.const.stages]).toEqual([...schema.definitions.Result.properties.stage.enum]);
});

test("every stage declares its own grant, and a stage child starts without the grant of its launch", () => {
  const stages = [...schema.definitions.Protocol.const.stages] as Parameters<typeof playgroundStageGrantMegabytesV1>[0][];
  expect(Object.keys(schema.definitions.Protocol.const.grants).sort()).toEqual([...stages].sort());
  for (const stage of stages) expect(playgroundStageGrantMegabytesV1(stage), stage).toBeGreaterThanOrEqual(256);
  expect(playgroundStageGrantMegabytesV1("renderer-engine")).toBe(3072);
  const child = ownGrantEnvironmentV1({ SEMIO_HOST_CAPACITY_GRANT: "g", SEMIO_HOST_CAPACITY_PLAN: "p", SEMIO_HOST_CAPACITY_DIRECTORY: "d", PATH: "x" });
  expect(child.SEMIO_HOST_CAPACITY_GRANT).toBeUndefined();
  expect(child.SEMIO_HOST_CAPACITY_PLAN).toBeUndefined();
  expect(child.SEMIO_HOST_CAPACITY_DIRECTORY).toBe("d");
  expect(child.PATH).toBe("x");
});

test("the client refuses an invalid request before it spawns anything", async () => {
  await expect(runPlaygroundStageV1(workspace, "session", { variant: "", profile: "prototype" })).rejects.toThrow();
});

test("a stage that needs its launch fails in its own child and the parent only sees the refusal", async () => {
  const before = process.memoryUsage().rss;
  await expect(runPlaygroundStageV1(workspace, "session", { variant: "bim", profile: "prototype" }, { environment: { [SCRIPT_PROCESS_INVOCATION_ENV]: undefined, SEMIO_HOST_CAPACITY: "off" } })).rejects.toThrow(/failed \(1\)/);
  expect(process.memoryUsage().rss - before).toBeLessThan(256 * 1024 * 1024);
}, 120_000);

test("every playground function the stage handlers call is exported by the playground module", async () => {
  const names = [...new Set([...readFileSync(join(import.meta.dirname, "../🏭️handlers/🟦️.ts"), "utf8").matchAll(/\bplayground\.([A-Za-z0-9_]+)/g)].map(match => match[1]!))].filter(name => name !== "stage");
  const playground = await import("../../🟦️.ts") as Record<string, unknown>;
  expect(names.length).toBeGreaterThan(5);
  for (const name of names) expect(typeof playground[name], name).toBe("function");
});

 test("the stage renders source admission refusals in selected languages without losing values", async () => {
  const { playgroundStageFailureV1 } = await import("../🟦️.ts");
  const { refuseProcessV1 } = await import("../../../../../../../../../🔨️modules/🏃️process/📖️texts/🟦️.ts");
  const error = refuseProcessV1("breach", "source.boundary-exceeded", { crate: "semio-plugin-decl-app", files: 30, maxFiles: 32, bytes: 313774, maxBytes: 262144 });
  const en = playgroundStageFailureV1(error, { SEMIO_LANGUAGE: "en" }), de = playgroundStageFailureV1(error, { SEMIO_LANGUAGE: "de" }), both = playgroundStageFailureV1(error, {});
  expect(en.code).toBe(1);
  for (const text of [en.text, de.text, both.text]) for (const value of ["semio-plugin-decl-app", "313774", "262144"]) expect(text).toContain(value);
  expect(en.text).not.toBe(de.text);
  expect(both.text).toBe(en.text + "\n" + de.text);
  const plain = new Error("plain");
  expect<string | undefined>(playgroundStageFailureV1(plain, {}).text).toBe(plain.stack);
 });

test("the stage keeps the message of an error whose stack header lost it", async () => {
  const { playgroundStageFailureV1 } = await import("../🟦️.ts");
  const headless = new Error("Compiler store has foreign open descriptors {}");
  headless.stack = "Error\n    at name (file.ts:1:1)";
  const text = playgroundStageFailureV1(headless, {}).text;
  expect(text.split("\n")[0]).toBe("Error: Compiler store has foreign open descriptors {}");
  expect(text).toContain("at name (file.ts:1:1)");
});
