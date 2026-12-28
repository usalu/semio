/** 🧹 Reclaims the rebuildable loose cache from the inactive December 25 Forms scratch checkout. */
import { lstat, readdir, realpath, rm, statfs } from "node:fs/promises";
import { join } from "node:path";

const scratch = "/private/tmp/claude-501/formsapp";
const oldCompiler = "/Users/ueli/.l/519b";
const cache = join(scratch, ".cache/b/r/m");
const destinations = [join(cache, "u"), join(cache, "cargo/home/registry/src")];
const oldestAllowedChange = Date.parse("2026-12-26T03:00:00Z");
const uid = process.getuid?.();

async function inspection(root: string, device: number): Promise<number> {
  const stat = await lstat(root);
  if (!stat.isDirectory() || await realpath(root) !== root) throw Error(`Physical cache directory required: ${root}`);
  let bytes = 0;
  const pending = [root];
  while (pending.length) {
    const path = pending.pop()!;
    const entry = await lstat(path);
    if (entry.dev !== device || entry.uid !== uid || entry.mtimeMs > oldestAllowedChange) {
      throw Error(`Current, foreign or mounted cache entry: ${path}`);
    }
    bytes += entry.blocks * 512;
    if (entry.isDirectory()) for (const name of await readdir(path)) pending.push(join(path, name));
  }
  return bytes;
}

function checkIdle(): void {
  const check = Bun.spawnSync(["/usr/sbin/lsof", "-n", "-P", "-u", String(uid)], {maxBuffer: 24_000_000});
  if (check.exitCode !== 0 || check.stdout.toString().split("\n").some(line => line.includes("/tmp/claude-501/formsapp") || line.includes(oldCompiler))) {
    throw Error("The old Forms scratch checkout or its compiler image may be in use");
  }
}

if (process.platform !== "darwin" || uid !== 501 || await realpath(scratch) !== scratch) throw Error("Exact old local Forms scratch checkout required");
const device = (await lstat(scratch)).dev;
const before = await statfs(scratch);
const totals = [];
for (const destination of destinations) totals.push(await inspection(destination, device));
checkIdle();
console.log(JSON.stringify({candidates: destinations, allocatedBytes: totals, hostFreeBefore: before.bavail * before.bsize}));
if (process.argv.slice(2).join(" ") === "--apply") {
  for (const destination of destinations) {
    checkIdle();
    await rm(destination, {recursive: true, force: false});
    console.log(`Reclaimed old loose cache ${destination}`);
  }
  const after = await statfs(scratch);
  console.log(JSON.stringify({hostFreeAfter: after.bavail * after.bsize, delta: after.bavail * after.bsize - before.bavail * before.bsize}));
}
