import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { readHistoryArchiveV1 } from "./catalog-history-handoff.ts";
import { mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { sourcingAcceptanceCutV1, withSourcingAcceptanceSourceV1 } from "./sourcing-acceptance-source.ts";
import { validateVerdicts } from "./functional-artifact-binding.ts";

const root = process.cwd();
const launcher = Number(process.argv[2]);
const discover = process.argv[3] === "--retained";
const selectedCut = discover ? undefined : sourcingAcceptanceCutV1(process.argv[3]);
assert.ok(Number.isSafeInteger(launcher) && launcher > 1, "Provide the managed Sourcing launcher PID");
const activation = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
const catalogPolicy = JSON.parse(await readFile(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
process.env.SEMIO_PLUGIN_CATALOG ??= join(root, catalogPolicy.outputRoot);
const plugin = join(activation, "../../🔌️plugin");
const { readActivationReceipt, preparedComponentVerdict } = await import(join(activation, "🟦️.ts"));
const { stagedComponentFacts } = await import(join(activation, "🔍️freshness/🟦️.ts"));
const { activationComponentDigestV1 } = await import(join(activation, "🔖️identity/🟦️.ts"));
const { moduleDirectoryName } = await import(join(plugin, "📇️registry/📦️deployment/🟦️.ts"));
const { runtimeCatalogBuildInventoryV1 } = await import(join(plugin, "📇️registry/📖️catalog-view/🟦️.ts"));
const { listServeInstancesV1, serveInstanceLayoutV1, readServeInstanceLeaseV1 } = await import(join(activation, "🪪️instance/🟦️.ts"));
const { systemAncestryV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
const ancestry = (pid: number) => systemAncestryV1(process.platform, pid, 32);
const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
const cutsDirectory = join(repositoryCachePartitionRootDataV1(root, "products"), "c");
const started = ancestry(launcher).find((row: { pid: number }) => row.pid === launcher)?.started;
assert.ok(started, "Managed launcher is unavailable");
const out = join(import.meta.dir, "🗑️generated", `managed-${Date.now()}`);
await mkdir(out);
const expected = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];

for (;; await Bun.sleep(5000)) {
  assert.equal(ancestry(launcher).find((row: { pid: number }) => row.pid === launcher)?.started, started, "Managed launcher exited");
  const entries = discover ? await readdir(cutsDirectory, { withFileTypes: true }).catch(error => { if (error.code === "ENOENT") return []; throw error; }) : [];
  const cuts = discover ? entries.filter(entry => entry.isDirectory() && /^[a-f0-9]{64}$/u.test(entry.name)).map(entry => sourcingAcceptanceCutV1(entry.name)) : [selectedCut];
  const live = cuts.flatMap(cut => listServeInstancesV1(root, "prototype", undefined, cut).filter((row: { variant: string; state: string; pid: number }) => row.variant === "sourcing" && row.state === "serving" && ancestry(row.pid).some((item: { pid: number; started: string }) => item.pid === launcher && item.started === started)).map((lease: NonNullable<ReturnType<typeof readServeInstanceLeaseV1>>) => ({ lease, cut })));
  assert.ok(live.length <= 1, "More than one Sourcing serve belongs to this launcher");
  if (live.length === 0) continue;
  const { lease, cut } = live[0];
  const layout = serveInstanceLayoutV1(root, lease.owner, "sourcing", "prototype", cut);
  const receipt = readActivationReceipt(layout.activation);
  assert.deepEqual(receipt.plugins.map((entry: { pluginId: string }) => entry.pluginId).sort(), expected, "The serve must activate all four components");
  assert.equal(receipt.variant, "sourcing");
  assert.equal(receipt.profile, "prototype");
  const url = new URL("/", lease.origin);
  assert.match(url.origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]{3,4}$/u);
  const ready = await fetch(url, { signal: AbortSignal.timeout(5000), redirect: "error" }).catch(() => undefined);
  if (ready?.status !== 200) continue;
  await ready.body?.cancel();
  const verify = async () => {
    assert.deepEqual(readServeInstanceLeaseV1(layout), lease, "Managed serve lease changed");
    assert.deepEqual(readActivationReceipt(layout.activation), receipt, "Managed activation receipt changed");
    const directories = runtimeCatalogBuildInventoryV1().moduleDirectories;
    return withSourcingAcceptanceSourceV1(root, cut, async ({ sourceRoot, ingressSha256 }) => {
      for (const row of receipt.plugins) {
        const verdict = preparedComponentVerdict(stagedComponentFacts(layout.modules, row.pluginId, sourceRoot), {});
        assert.equal(verdict.kind, "prepared", `${row.pluginId}: ${verdict.detail ?? "not prepared"}`);
        assert.ok(row.sourceContentSha256 && /^[a-f0-9]{64}$/u.test(row.sourceContentSha256), `${row.pluginId} source identity required`);
        const directory = join(layout.modules, moduleDirectoryName(row.pluginId, directories));
        assert.equal(await activationComponentDigestV1(directory, AbortSignal.timeout(60_000)), row.artifactSha256, `${row.pluginId} served bytes differ from the instance receipt`);
      }
      assert.deepEqual(readServeInstanceLeaseV1(layout), lease, "Managed serve lease changed during artifact verification");
      assert.deepEqual(readActivationReceipt(layout.activation), receipt, "Managed activation receipt changed during artifact verification");
      return ingressSha256;
    });
  };
  const ingressSha256 = await verify();
  await writeFile(join(out, "ready.json"), JSON.stringify({ lease, receipt, ingressSha256, ...(cut ? { sourceCutDigest: cut.sourceDigest } : {}) }) + "\n", { flag: "wx" });
  const result = Bun.spawn([process.execPath, join(import.meta.dir, "run-all-journeys.ts")], {
    cwd: root,
    env: { ...process.env, LANGS: "en de", SOURCING_URL: url.href, JOURNEY_OUTPUT: join(out, "journeys") },
    stdin: "ignore",
    stdout: "inherit",
    stderr: "inherit",
  });
  const status = await result.exited;
  assert.equal(await verify(), ingressSha256, "Sourcing source changed during the journeys");
  if (status === 0) {
    for (const name of ["journey", "editing", "history", "surfaces", "collaboration", "operations"]) {
      validateVerdicts(JSON.parse(await readFile(join(out, "journeys", name, `${name}.json`), "utf8")), name);
    }
    if (cut) {
      const history = await readFile(join(out, "journeys", "history", "history.json"));
      const rows = JSON.parse(history.toString("utf8"));
      const { evidence } = await readHistoryArchiveV1(rows, "en", join(out, "journeys", "history"));
      assert.equal(await verify(), ingressSha256, "Sourcing source changed before History receipt");
      const ready = await readFile(join(out, "ready.json"));
      const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
      await writeFile(join(out, "history-complete.json"), JSON.stringify({ version: 1, sourceCutDigest: cut.sourceDigest, launcher, launcherStarted: started, readySha256: digest(ready), historySha256: digest(history), archiveSha256: evidence.sha256, archiveFile: evidence.archiveFile, uiCounts: evidence.uiCounts }) + "\n", { flag: "wx", mode: 0o600 });
    }
  }
  process.exit(status);
}
