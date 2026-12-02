import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const conformance = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📐️conformance");
const { runConformanceV1 } = await import(pathToFileURL(resolve(conformance, "🏃️runner/🟦️.ts")).href);
const backend = process.argv.includes("--bazel") ? "bazel" : "nx";
const backendFolder = backend === "bazel" ? "🏗️bazel" : "🧶️nx";
const { driver } = await import(pathToFileURL(resolve(conformance, "../🔧️tools", backendFolder, "📐️conformance/🟦️.ts")).href);
const set = JSON.parse(await readFile(resolve(conformance, "📋️scenarios/🔣️.json"), "utf8"));
const full = process.argv.includes("--all");
const scratch = fileURLToPath(new URL(`./🗑️generated/${backend}-native-conformance-${full ? "full" : "smoke"}/`, import.meta.url));
const selected = backend === "bazel" ? ["concurrent-disjoint", "remote-cache"] : ["plan-closure", "run-cold"];
const report = await runConformanceV1(set, [backend], full ? "all" : selected, {
  scratch,
  runtime: process.execPath,
  stubSource: await readFile(resolve(conformance, "🎭️stub/🟦️.ts"), "utf8"),
  signal: AbortSignal.timeout(full || backend === "bazel" ? 360000 : 60000),
  loadDriver: async () => ({
    ...driver,
    async prepare(input) {
      const session = await driver.prepare(input);
      return {
        ...session,
        async run(targets, options, signal) {
          const result = await session.run(targets, options, signal);
          if (result.exitCode !== 0) console.error(targets, result.exitCode, result.output);
          return result;
        },
      };
    },
  }),
  startRemote: async () => {
    const { startRemoteCacheServerV1 } = await import(pathToFileURL(resolve(conformance, "../🌐️remote-cache/🖥️server/🟦️.ts")).href);
    const server = await startRemoteCacheServerV1({ directory: resolve(scratch, "remote"), host: "127.0.0.1", port: 0, maximumBytes: 1 << 30, maximumEntryBytes: 1 << 28, maximumAgeDays: 1, defaultInstance: "main", tokens: {} });
    return { url: server.url + "/main", stop: () => server.stop() };
  },
  now: Date.now,
  progress: async stage => { console.error(stage); },
});
console.log(JSON.stringify(report, null, 2));
process.exitCode = Number(report.failed > 0);
