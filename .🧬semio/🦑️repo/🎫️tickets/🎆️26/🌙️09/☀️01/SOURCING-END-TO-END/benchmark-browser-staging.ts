import { strict as assert } from "node:assert";
import { mkdir, mkdtemp, readdir, rm, stat } from "node:fs/promises";
import { join } from "node:path";

const workspace = process.cwd();
const dev = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
const { stageServeInstanceComponentV1 } = await import(join(dev, "🪪️instance/🟦️.ts"));
const { activationComponentDigestV1 } = await import(join(dev, "🔖️identity/🟦️.ts"));
const sourceModuleRoot = join(workspace, ".cache/b/p/m/browser/prototype/instances/48764fda7a1480f4/sourcing/modules");
const pluginId = "sourcing-module-windows", directoryName = "🪟️sourcing-module-windows";
const source = join(sourceModuleRoot, directoryName), expectedSourceDigest = await activationComponentDigestV1(source);
const scratch = await mkdtemp(join(import.meta.dir, "🗑️generated", "activation-bench-"));
const files = await readdir(source, { recursive: true, withFileTypes: true });
let bytes = 0;
for (const file of files) if (file.isFile()) bytes += (await stat(join(file.parentPath, file.name))).size;
const samples = { singlePass: [], withHook: [] } as Record<"singlePass" | "withHook", number[]>;
const median = (ms: number[]) => {
  const ordered = ms.toSorted((a, b) => a - b);
  const middle = Math.floor(ordered.length / 2);
  return (ordered[middle - 1] + ordered[middle]) / 2;
};
const cpuMs = { singlePass: [], withHook: [] } as Record<"singlePass" | "withHook", number[]>;
const control = process.argv.includes("--control");
try {
  for (let index = 0; index < 7; index++) {
    const modes = !control ? ["singlePass"] as const : index % 2 === 0 ? ["singlePass", "withHook"] as const : ["withHook", "singlePass"] as const;
    for (const mode of modes) {
      const root = join(scratch, index + (mode === "singlePass" ? "-s" : "-h"));
      await mkdir(root);
      const start = performance.now(), cpuStart = process.cpuUsage();
      const row = await stageServeInstanceComponentV1({ variant: "sourcing", profile: "prototype", activation: join(root, "a"), modules: join(root, "m") }, { sourceModuleRoot, pluginId, directoryName, expectedSourceDigest, ...(mode === "withHook" ? { beforePublish: () => {} } : {}) });
      if (index > 0) {
        const cpu = process.cpuUsage(cpuStart);
        samples[mode].push(performance.now() - start);
        cpuMs[mode].push((cpu.user + cpu.system) / 1000);
      }
      assert.deepEqual(row, { pluginId, artifactSha256: expectedSourceDigest, changed: true });
      await rm(root, { recursive: true, force: true });
    }
  }
  assert.equal(await activationComponentDigestV1(source), expectedSourceDigest);
  console.log(JSON.stringify({ bytes, digest: expectedSourceDigest, milliseconds: samples, medianMs: median(samples.singlePass), cpuMedianMs: median(cpuMs.singlePass), ...(control ? { controlMedianMs: median(samples.withHook), controlCpuMedianMs: median(cpuMs.withHook) } : {}) }));
} finally {
  await rm(scratch, { recursive: true, force: true });
}
