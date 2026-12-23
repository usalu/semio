import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { storageGateV1, retainedBatchBytesV1, type RetainedAttemptV1, type RetainedContextV1, type RetainedObservationV1 } from "../🟦️.ts";
import { componentBatchesV1, unitGraphHistoryKeyV1 } from "../../🟦️.ts";
import component from "../../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const MiB = 1024 ** 2;
type Case = Readonly<{ name: string; current: RetainedContextV1; attempt: RetainedAttemptV1 | null; predictedMiB: number; charges: readonly { key: string; bytes: number }[]; observed: Readonly<Record<string, { size: number; modifiedNs: string }>>; reserveMiB: number; headroomMiB: number; creditMiB: number; neededMiB: number; admitted: boolean }>;
const fixtures = JSON.parse(readFileSync(new URL("./🧫️fixtures/warm-batch-credit.json", import.meta.url), "utf8")) as { cases: Case[] };
const oracle = fileURLToPath(new URL("./🐍️oracle/🐍️.py", import.meta.url));
const python = (cases: unknown): any[] => { const result = spawnSync(testPythonV1() ?? "python3", ["-I", oracle], { input: JSON.stringify(cases), encoding: "utf8", maxBuffer: 1 << 26 }); expect(result.status, result.stderr).toBe(0); return JSON.parse(result.stdout); };

test("a warm final pass is charged only for what it still writes, and the Python model agrees", () => {
  const independent = python(fixtures.cases.map((row) => ({ kind: "batch", bytes: row.predictedMiB * MiB, current: row.current, attempt: row.attempt, charges: row.charges, observed: row.observed })));
  fixtures.cases.forEach((row, index) => {
    const observe = (path: string): RetainedObservationV1 => row.observed[path];
    const credited = retainedBatchBytesV1({ bytes: row.predictedMiB * MiB, charges: row.charges }, row.current, row.attempt ?? undefined, observe);
    expect(credited.credit, row.name).toBe(row.creditMiB * MiB);
    expect(independent[index], row.name).toEqual({ bytes: credited.bytes, credit: credited.credit });
    const gate = storageGateV1({ headroomBytes: row.headroomMiB * MiB, reserveBytes: row.reserveMiB * MiB, predictedBytes: credited.bytes, running: [] });
    expect(gate.neededBytes, row.name).toBe(row.neededMiB * MiB);
    expect(gate.admitted, row.name).toBe(row.admitted);
  });
});

test("a batch lists the charge of every keyed unit it counts, so a witness can credit them", () => {
  const vector = JSON.parse(JSON.stringify(component.batches).replaceAll("path+file:///w", "path+" + pathToFileURL(resolve("/w")).href));
  expect(vector.graph.units.map((unit: any) => unitGraphHistoryKeyV1(unit, vector.pass.profile))).toEqual(vector.keys);
  const [whole] = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as any, 1_000_000, vector.footprints);
  expect([...whole!.charges].sort((a, b) => a.key.localeCompare(b.key))).toEqual([
    { key: "base@base|wasm32-wasip2|release+cgu-16|lib", bytes: 100 },
    { key: "comp-a@comp_a|wasm32-wasip2|release+cgu-16|cdylib", bytes: 50 },
    { key: "comp-b@comp_b|wasm32-wasip2|release+cgu-16|cdylib", bytes: 70 },
    { key: "extra@extra|wasm32-wasip2|release|lib", bytes: 95 },
  ]);
  expect(whole!.bytes).toBe(615);
});

test("the driver credits proven present units before it admits and records every finished unit before each admission and for the next attempt", () => {
  const driver = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  expect(driver).toContain("retainedBatchBytesV1(row, retainedContext, retained.ledger.attempt, observeRetainedFileV1)");
  expect(driver).toContain("retainRunUnitsV1(options.retained.ledger, retainedWitness, broker.units(), supersededUnits)");
  expect(driver.indexOf("retainRunUnits();")).toBeGreaterThan(-1);
  expect(driver.indexOf("retainRunUnits();")).toBeLessThan(driver.indexOf("const predicted = netBatch(planned)"));
  expect(driver.lastIndexOf("retainRunUnits();")).toBeGreaterThan(driver.indexOf("await admitPassStorageV1({"));
  expect(driver.indexOf("retainedBatchBytesV1(row")).toBeLessThan(driver.indexOf("admitNativeBuildUpfrontV1({"));
  expect(driver.indexOf("const predicted = netBatch(planned)")).toBeGreaterThan(-1);
  expect(driver.indexOf("const predicted = netBatch(planned)")).toBeLessThan(driver.indexOf("await admitPassStorageV1({"));
});

test("only a content-addressed source snapshot and the toolchain digest witness an earlier attempt", () => {
  const stages = readFileSync(new URL("../../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts", import.meta.url), "utf8");
  expect(stages).toContain("options.snapshotDigest===undefined?{}:{retained:{ledger:retainedUnits,source:options.snapshotDigest,toolchain:store.toolchain.digest}}");
});
