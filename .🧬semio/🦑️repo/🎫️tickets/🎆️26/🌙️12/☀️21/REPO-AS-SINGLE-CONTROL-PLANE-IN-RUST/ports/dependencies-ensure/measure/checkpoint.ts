/** ⏱️ Times the read-only parts of `requireJavascriptDependencyStoreFrameV1` that need no issued authority, per call. */
import { realpathSync } from "node:fs";
import { join, resolve } from "node:path";

const repository = resolve(import.meta.dir.slice(0, import.meta.dir.indexOf("/.🧬semio/")));
const caching = join(repository, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching");
const { repositoryLeaseDirectoryV1 } = await import(join(caching, "💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
const { resourceLeasePathV1 } = await import(join(repository, "🧰️framework/🔨️modules/🏃️process/🔒️leases/🟦️.ts"));
const store = join(repository, ".cache/b/d/m");

function time(name: string, calls: number, body: () => unknown): void {
  const from = performance.now();
  for (let index = 0; index < calls; index++) body();
  console.log(JSON.stringify({ name, microseconds: Math.round(((performance.now() - from) * 1000) / calls) }));
}

time("leaseDirectory", 500, () => repositoryLeaseDirectoryV1(repository));
time("storeIdentity", 2000, () => realpathSync(store));
const directory = repositoryLeaseDirectoryV1(repository);
time("leasePath", 2000, () => resourceLeasePathV1(directory, "bindings:" + repository));
