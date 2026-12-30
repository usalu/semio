const fs = require("node:fs");
const path = require("node:path");
const crypto = require("node:crypto");

const runs = process.argv[2];
const generated = path.join(__dirname, "🗑️generated");
const digest = file => crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex");
const free = () => { const s = fs.statfsSync(runs); return s.bavail * s.bsize; };
const originals = new Map();
for (const name of fs.readdirSync(runs).filter(name => /^2026122[0-5]T/u.test(name))) {
  const dir = path.join(runs, name);
  try {
    const run = JSON.parse(fs.readFileSync(path.join(dir, "run.json"), "utf8"));
    const file = path.join(dir, "output.log");
    const stat = fs.lstatSync(file);
    if (!run.finishedAtMs || !stat.isFile() || stat.nlink !== 1 || stat.size < 25 * 1024 * 1024 || stat.uid !== process.getuid()) continue;
    const entries = originals.get(stat.size) ?? [];
    entries.push({ file, stat });
    originals.set(stat.size, entries);
  } catch (error) {
    if (error.code !== "ENOENT") throw error;
  }
}
const equalStat = (expected, held) => held.isFile() && expected.dev === held.dev && expected.ino === held.ino &&
  expected.size === held.size && expected.mtimeMs === held.mtimeMs && expected.nlink === held.nlink;
const before = free();
const temp = fs.mkdtempSync(path.join(generated, "rl"));
let retired = 0;
let bytes = 0;
try {
  for (const entries of originals.values()) {
    if (entries.length < 2) continue;
    const canon = new Map();
    for (const item of entries) {
      const hash = digest(item.file);
      const original = canon.get(hash);
      if (original === undefined) { canon.set(hash, item); continue; }
      const copy = path.join(temp, "o");
      if (!equalStat(original.stat, fs.lstatSync(original.file)) || !equalStat(item.stat, fs.lstatSync(item.file))) continue;
      require("node:child_process").execFileSync("/bin/cp", ["-c", original.file, copy]);
      if (digest(copy) !== hash || !equalStat(item.stat, fs.lstatSync(item.file)) || digest(item.file) !== hash) throw new Error("Old output changed during duplicate check");
      fs.chmodSync(copy, item.stat.mode & 0o777);
      fs.utimesSync(copy, item.stat.atime, item.stat.mtime);
      fs.renameSync(copy, item.file);
      retired++;
      bytes += item.stat.blocks * 512;
    }
  }
} finally {
  fs.rmSync(temp, { recursive: true, force: true });
}
console.log(JSON.stringify({ retired, formerDuplicateBlocks: bytes, beforeFree: before, afterFree: free() }));
