import { test } from "bun:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { runResumablePhasesV1, type PhaseDeclarationV1 } from "../../🟦️.ts";
import { diskPhaseStoreV1 } from "../../💾️disk-store/🟦️.ts";
import { CATALOG_HUB_PHASE_V1, catalogGenerationIdV1, catalogPackagePhaseV1, catalogPhaseDeclarationsV1, decodeCatalogPackageStateV1, verifyCatalogPackageFilesV1, witnessCatalogFilesV1, type CatalogPackagePhaseV1 } from "../🟦️.ts";

const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const COMMON = { recipe: "release/model", lockfileSha256: sha("lock"), toolchain: "rustc 1.99.0", target: "wasm32-wasip2" };
type Fixture = { packages: { pluginId: string; dependencies: string[] }[]; scenarios: { name: string; changed: string[]; rebuilt: string[] }[]; crashAfter: string[] };

/** 🧪️ One world: a stage root with real files, a disk phase store and the log of everything that ran. */
function world(fixture: Fixture, base: string, options: { changed?: readonly string[]; crashAt?: string; hostSha256?: string } = {}) {
  const stage = join(base, "stage"), calls: string[] = [];
  const packages: CatalogPackagePhaseV1[] = fixture.packages.map(({ pluginId, dependencies }) => {
    const input = sha(options.changed?.includes(pluginId) ? `edited-${pluginId}` : `source-${pluginId}`);
    const state = async (prerequisites: ReadonlyMap<string, ReturnType<typeof decodeCatalogPackageStateV1>>) => {
      if (pluginId === options.crashAt) throw new Error("owner terminated");
      calls.push(pluginId);
      const path = `packages/${pluginId}/component.wasm`, upstream = [...prerequisites.values()].map(row => row.files[0]!.sha256).join(",");
      mkdirSync(dirname(join(stage, path)), { recursive: true });
      writeFileSync(join(stage, path), `wasm:${pluginId}:${input}:${upstream}`);
      return { schema: "semio.hub.catalog-package-state/v1" as const, pluginId, parts: { version: 1 }, files: witnessCatalogFilesV1(stage, [path]) };
    };
    return { pluginId, dependencies, inputHashes: [input], features: [], run: state, verify: async row => verifyCatalogPackageFilesV1(stage, row) };
  });
  return { stage, calls, declarations: catalogPhaseDeclarationsV1(COMMON, packages, options.hostSha256 ?? sha("host-a")), store: () => diskPhaseStoreV1(join(base, "receipts")) };
}

const hub = (calls: string[]): PhaseDeclarationV1[] => [{ phase: CATALOG_HUB_PHASE_V1, needs: [], inputHashes: [sha("hub-source")], features: [], ...COMMON, target: "host", run: async () => { calls.push("hub"); return new TextEncoder().encode("hub-build"); } }];

export async function createTrustedCatalogResumeTests() {
  const fixture: Fixture = JSON.parse(readFileSync(join(import.meta.dirname, "🧫️fixtures", "🔣️.json"), "utf8"));
  const generation = catalogGenerationIdV1([{ pluginId: "stdio", cargoPackage: "a", componentPackageId: "b", outputName: "c.wasm", linkedCodecRegistry: null, opensDocuments: false }]);
  const temporary: string[] = [];
  const fresh = () => { const base = mkdtempSync(join(tmpdir(), "semio-catalog-resume-")); temporary.push(base); return base; };
  try {
    const base = fresh(), events: string[] = [], publish = async () => { events.push("qualify", "cas"); };
    const crash = fixture.packages[fixture.crashAfter.length]!.pluginId, names = fixture.packages.map(row => row.pluginId);

    const first = world(fixture, base, { crashAt: crash });
    await runResumablePhasesV1(first.store(), generation, hub(first.calls), async () => {});
    await assert.rejects(runResumablePhasesV1(first.store(), generation, first.declarations, publish), /owner terminated/);
    assert.deepEqual(first.calls, ["hub", ...fixture.crashAfter]);
    assert.deepEqual(events, []);
    const kept = new Map<string, string>();
    for (const id of fixture.crashAfter) kept.set(id, JSON.parse((await first.store().readReceipt(catalogPackagePhaseV1(id)))!).receiptId);
    assert.equal(await first.store().readReceipt(catalogPackagePhaseV1(crash)), null);

    const second = world(fixture, base);
    const resumed = await runResumablePhasesV1(second.store(), generation, second.declarations, publish);
    assert.deepEqual(resumed.reused, fixture.crashAfter.map(catalogPackagePhaseV1));
    assert.deepEqual(second.calls, names.filter(id => !fixture.crashAfter.includes(id)));
    for (const [id, receiptId] of kept) assert.equal(resumed.receiptIds.get(catalogPackagePhaseV1(id)), receiptId);
    assert.deepEqual(events, ["qualify", "cas"]);

    const settled = world(fixture, base);
    await runResumablePhasesV1(settled.store(), generation, settled.declarations, async () => {});
    assert.deepEqual(settled.calls, []);

    rmSync(join(second.stage, "packages", names[0]!, "component.wasm"));
    const damaged = world(fixture, base);
    const repaired = await runResumablePhasesV1(damaged.store(), generation, damaged.declarations, async () => {});
    assert.deepEqual(repaired.rejected, [{ phase: catalogPackagePhaseV1(names[0]!), reason: "missing-output" }]);
    assert.deepEqual(damaged.calls, [names[0]]);

    for (const scenario of fixture.scenarios) {
      const dir = fresh();
      const baseline = world(fixture, dir);
      await runResumablePhasesV1(baseline.store(), generation, baseline.declarations, async () => {});
      const edited = world(fixture, dir, { changed: scenario.changed });
      await runResumablePhasesV1(edited.store(), generation, edited.declarations, async () => {});
      assert.deepEqual(edited.calls, scenario.rebuilt, scenario.name);
    }

    const hostDir = fresh(), firstHost = world(fixture, hostDir, { hostSha256: sha("host-a") });
    await runResumablePhasesV1(firstHost.store(), generation, firstHost.declarations, async () => {});
    const sameHost = world(fixture, hostDir, { hostSha256: sha("host-a") });
    await runResumablePhasesV1(sameHost.store(), generation, sameHost.declarations, async () => {});
    assert.deepEqual(sameHost.calls, []);
    const otherHost = world(fixture, hostDir, { hostSha256: sha("host-b") });
    await runResumablePhasesV1(otherHost.store(), generation, otherHost.declarations, async () => {});
    assert.deepEqual(otherHost.calls, names);

    const reversed = fixture.packages.slice().reverse().map(row => ({ pluginId: row.pluginId, dependencies: row.dependencies, inputHashes: [], features: [], run: async () => { throw new Error("never"); }, verify: async () => null }));
    assert.throws(() => catalogPhaseDeclarationsV1(COMMON, reversed, sha("host-a")), /before a dependency/u);
  } finally { for (const dir of temporary) rmSync(dir, { recursive: true, force: true }); }
  console.log("trusted-catalog-resume-tests: ok");
}

if (import.meta.main) await createTrustedCatalogResumeTests();

test("trusted catalog resume: owner terminated after two components, exact dependents rebuilt", async () => { await createTrustedCatalogResumeTests(); });
