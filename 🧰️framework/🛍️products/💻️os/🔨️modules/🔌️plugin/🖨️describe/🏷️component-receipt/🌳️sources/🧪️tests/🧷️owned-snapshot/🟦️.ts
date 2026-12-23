/** 🧷️ A run that owns a source snapshot judges its components against that snapshot; newer live sources are information, never a verdict.
 * @see ./🔣️.json
 * @see ./🐍️.py */
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { expect, test } from "bun:test";
import { testPythonV1 } from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import { captureCheckoutSnapshotV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1, holdOwnedRunSourceV1, judgedSourceRootV1, ownedSourceSnapshotEnvironmentV1 } from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🎯️run-source/🟦️.ts";
import type { ComponentReceiptV1 } from "@semio-tech/framework/component-receipt";
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1, parseComponentReceiptV1 } from "../../../🧬️schema/🟦️.ts";
import { COMPONENT_SOURCES_FILE, componentSourcesV1, componentsWithNewerSourcesV1, encodeComponentSourcesV1, readComponentSourceVerdictV1 } from "../../🟦️.ts";
import cases from "./🔣️.json" with { type: "json" };

const sha = (text: string): string => createHash("sha256").update(text).digest("hex");
const write = (path: string, text: string): void => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); };

test("the independent oracle agrees with the fixture", () => {
  const run = spawnSync(testPythonV1(), ["-I", join(import.meta.dir, "🐍️.py"), join(import.meta.dir, "🔣️.json")], { encoding: "utf8" });
  expect(run.stderr).toBe("");
  expect(run.status).toBe(0);
});

test("an owned snapshot is the judged source of its run and the live tree only informs", async () => {
  const base = realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "os-"))), live = join(base, "live"), module = join(base, "module");
  const environment = { SEMIO_LAND_CACHE: join(base, "base"), SEMIO_LANGUAGE: "en" };
  const previous = process.env.SEMIO_LAND_CACHE;
  process.env.SEMIO_LAND_CACHE = environment.SEMIO_LAND_CACHE;
  try {
    write(join(live, cases.source), cases.before);
    write(join(live, "Cargo.toml"), cases.manifest);
    const snapshot = await captureCheckoutSnapshotV1({ workspace: live, state: join(base, "state"), environment, entries: ["crate", "Cargo.toml"], readOnly: false, retention: { minimumFreeBytes: 0 } });
    const sources = componentSourcesV1([[cases.source, sha(cases.before)]]);
    write(join(module, COMPONENT_SOURCES_FILE), encodeComponentSourcesV1(sources));
    write(join(module, COMPONENT_RECEIPT_FILE), encodeComponentReceiptV1({ schema: "semio.plugin.component-receipt/v1", pluginId: cases.pluginId, packageId: "semio:demo", profile: "release", target: "wasm32-wasip2", wasmSha256: "1".repeat(64), wasmBytes: 14056513, semanticDescriptorSha256: "2".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: sources.sourceTreeDigest, provenanceSha256: "3".repeat(64) } as ComponentReceiptV1));
    expect(parseComponentReceiptV1(readFileSync(join(module, COMPONENT_RECEIPT_FILE), "utf8")).pluginId).toBe(cases.pluginId);
    const owned = { ...environment, ...ownedSourceSnapshotEnvironmentV1(snapshot.root) }, modules = [[cases.pluginId, module]] as const;
    expect(OWNED_SOURCE_SNAPSHOT_ENVIRONMENT_V1).toBe(cases.environmentVariable);
    expect(componentsWithNewerSourcesV1(modules, live)).toEqual(cases.expected.newerBefore);
    write(join(live, cases.source), cases.after);
    expect(judgedSourceRootV1(live, environment)).toBe(live);
    expect(judgedSourceRootV1(live, owned)).toBe(snapshot.root);
    expect(judgedSourceRootV1(join(base, "other"), owned)).toBe(join(base, "other"));
    expect(readComponentSourceVerdictV1(module, live, environment).kind).toBe(cases.expected.live);
    expect(readComponentSourceVerdictV1(module, live, owned).kind).toBe(cases.expected.owned);
    expect(componentsWithNewerSourcesV1(modules, live)).toEqual(cases.expected.newerAfter);
    expect(await holdOwnedRunSourceV1(environment, live)).toBeUndefined();
    expect(await holdOwnedRunSourceV1(owned, live)).toMatchObject({ root: snapshot.root, digest: snapshot.digest });
    await expect(holdOwnedRunSourceV1({ ...environment, ...ownedSourceSnapshotEnvironmentV1(live) }, live)).rejects.toThrow();
  } finally {
    if (previous === undefined) delete process.env.SEMIO_LAND_CACHE; else process.env.SEMIO_LAND_CACHE = previous;
    rmSync(base, { recursive: true, force: true });
  }
}, 60_000);
