import { spawnSync } from "node:child_process";
import { chmodSync, lstatSync, readdirSync, realpathSync } from "node:fs";
import { rm } from "node:fs/promises";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const identifier = process.argv[2];
if (process.platform !== "darwin" || !identifier || !/^[0-9a-f]{8,64}$/u.test(identifier)) throw Error("Expected a Darwin machine-state directory identifier");
const base = join(homedir(), "Library", "Caches", "semio", "state");
const retiredAt = process.argv.find(arg => arg.startsWith("--retired-at="))?.split("=")[1];
if (retiredAt !== undefined && !/^\d{13}$/u.test(retiredAt)) throw Error("Expected a valid retirement timestamp");
const target = join(base, retiredAt === undefined ? identifier : `.orphan-${identifier}-${retiredAt}`);
const original = lstatSync(target);
if (!original.isDirectory() || realpathSync(target) !== target) throw Error("Expected a canonical state directory");
const modulePath = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧟️orphan-state-roots/🟦️.ts");
const { realOrphanStateRootPortsV1, sweepOrphanStateRootsV1 } = await import(pathToFileURL(modulePath).href);
const signal = AbortSignal.timeout(90_000);
const own = process.env.SEMIO_MACHINE_STATE_DIRECTORY ?? resolve(workspace, ".cache");
const ports = realOrphanStateRootPortsV1({ checkout: workspace, own, signal });

function newestWrite(root: string) {
  const pending = [root];
  let visited = 0;
  let newest = 0;
  while (pending.length) {
    if (++visited > 600_000) throw Error("Machine-state inventory exceeded the extended scan bound");
    const path = pending.pop()!;
    const item = lstatSync(path);
    newest = Math.max(newest, item.mtimeMs, item.ctimeMs);
    if (item.isDirectory()) for (const name of readdirSync(path)) pending.push(join(path, name));
  }
  console.log(JSON.stringify({ visited, newestWrite: new Date(newest).toISOString() }));
  return newest;
}

function requireUnused(root: string) {
  for (const [command, args] of [["lsof", ["-nP", "-Fn"]], ["mount", []], ["ps", ["-axww", "-o", "command="]]] as const) {
    const census = spawnSync(command, args, { encoding: "utf8", timeout: 20_000, maxBuffer: 32 * 1024 * 1024 });
    if (census.status !== 0 || census.stdout.includes(root)) throw Error(`${command} did not establish an unused state root`);
  }
  const current = lstatSync(root);
  if (current.dev !== original.dev || current.ino !== original.ino || current.ctimeMs !== original.ctimeMs)
    throw Error("State root changed during collection");
}

if (retiredAt !== undefined) {
  requireUnused(target);
  const inventory = ports.consumers(target);
  if (inventory.links !== 0 || inventory.pointers !== 0 || inventory.leases !== 0)
    throw Error("Retired cache has a consumer");
  const pending = [target];
  while (pending.length) {
    const path = pending.pop()!;
    const item = lstatSync(path);
    if (!item.isDirectory()) continue;
    if (item.uid !== process.getuid?.() || item.dev !== original.dev) throw Error("Unexpected ownership of a retired cache directory");
    if ((item.mode & 0o200) === 0) chmodSync(path, item.mode | 0o200);
    for (const name of readdirSync(path)) pending.push(join(path, name));
  }
  await rm(target, { recursive: true, force: false });
  console.log(JSON.stringify({ result: "purged", retiredAt }));
} else {
  const dryRun = !process.argv.includes("--apply");
  const result = await sweepOrphanStateRootsV1({ ...ports,
    bases: () => ports.bases().filter(row => row.base === base),
    roots: () => [identifier],
    trash: () => [],
    newestWrite,
    remove: (root: string) => {
      requireUnused(root);
      ports.remove(root);
    },
  }, { dryRun, signal });
  console.log(JSON.stringify(result, null, 2));
  if (result.length !== 1 || result[0].result !== (dryRun ? "would-remove" : "removed")) process.exitCode = 1;
}
