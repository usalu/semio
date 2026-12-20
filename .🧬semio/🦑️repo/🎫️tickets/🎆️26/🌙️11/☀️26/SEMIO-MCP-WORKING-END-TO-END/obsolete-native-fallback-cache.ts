import { spawnSync } from "node:child_process";
import { existsSync, lstatSync, readdirSync, realpathSync, renameSync, statfsSync } from "node:fs";
import { rm } from "node:fs/promises";
import { homedir } from "node:os";
import { join } from "node:path";

const home = homedir();
const base = join(home, ".cache", "semio", "native-fallback");
const snapshotBases = readdirSync(join(home, ".l"), { withFileTypes: true })
  .filter(entry => entry.isDirectory() && /^[0-9a-f]{4}$/u.test(entry.name))
  .map(entry => join(home, ".l", entry.name, "c"));
const cutoff = Date.now() - 86400000;
const free = () => { const sample = statfsSync(base); return sample.bavail * sample.bsize; };
const before = free();

function census() {
  return [["lsof", ["-nP", "-Fn"]], ["mount", []], ["ps", ["-axww", "-o", "command="]]].map(([program, args]) => {
    const output = spawnSync(program as string, args as string[], { encoding: "utf8", timeout: 20_000, maxBuffer: 32 * 1024 * 1024 });
    if (output.status !== 0) throw Error(`Unable to inventory ${program}`);
    return output.stdout;
  });
}

function completeInventory(root: string, device: number, owner: number) {
  const pending = [root];
  let visited = 0;
  while (pending.length) {
    const path = pending.pop()!;
    if (++visited > 100_000) throw Error("Native cache inventory exceeded its bound");
    const item = lstatSync(path);
    if (item.dev !== device || item.uid !== owner || Math.max(item.mtimeMs, item.ctimeMs) >= cutoff) return false;
    if (item.isDirectory()) for (const name of readdirSync(path)) pending.push(join(path, name));
  }
  return true;
}

const live = census();
const selected = [];
for (const name of readdirSync(base)) {
  if (!/^[0-9a-f]{12}$/u.test(name) || live.some(table => table.includes(name)) || snapshotBases.some(root => existsSync(join(root, name)))) continue;
  const path = join(base, name);
  const entry = lstatSync(path);
  if (!entry.isDirectory() || realpathSync(path) !== path || entry.uid !== process.getuid?.() || !completeInventory(path, entry.dev, entry.uid)) continue;
  selected.push({ name, path, entry });
}
console.log(JSON.stringify({ candidates: selected.map(item => item.name), freeBefore: before }));
if (process.argv.includes("--apply")) {
  const checked = census();
  for (const { name, path, entry } of selected) {
    if (checked.some(table => table.includes(name)) || snapshotBases.some(root => existsSync(join(root, name)))) continue;
    const current = lstatSync(path);
    if (current.dev !== entry.dev || current.ino !== entry.ino || current.ctimeMs !== entry.ctimeMs) continue;
    const retired = join(base, `.retired-${name}-${process.pid}`);
    renameSync(path, retired);
    await rm(retired, { recursive: true, force: false });
    console.log(JSON.stringify({ removed: name, freeNow: free() }));
  }
}
