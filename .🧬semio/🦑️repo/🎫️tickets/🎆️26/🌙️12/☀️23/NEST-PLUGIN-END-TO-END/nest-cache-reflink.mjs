import {execFileSync} from "node:child_process";
import {createHash} from "node:crypto";
import {createReadStream, lstatSync, realpathSync, readdirSync, renameSync, rmSync, statSync} from "node:fs";
import {dirname, join, relative, resolve} from "node:path";
import {fileURLToPath} from "node:url";

const apply = process.argv.includes("--apply");
const {cloneTreeV1} = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🐑️clone/🟦️.ts"));
const ranges = new Map([["--small-files", [256, 2048]], ["--medium-files", [128, 256]]]);
const [minimumKiB, maximumKiB] = ranges.get(process.argv.find(argument => ranges.has(argument))) ?? [2048, Infinity];
const minimum = minimumKiB * 1024;
const maximum = maximumKiB * 1024;
const temporary = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", `reflink-${process.pid}.tmp`);
const hash = async path => {
  const digest = createHash("sha256");
  for await (const chunk of createReadStream(path)) digest.update(chunk);
  return digest.digest("hex");
};
const stamp = info => JSON.stringify([info.dev, info.ino, info.size, info.mtimeMs, info.ctimeMs, info.mode]);
const held = path => {
  try { return execFileSync("lsof", ["-t", "--", path], {encoding: "utf8"}).trim() !== ""; }
  catch (error) { if (error.status === 1 && !error.stdout?.trim() && !error.stderr?.trim()) return false; throw error; }
};
let candidates = 0, bytes = 0;
const visit = async (directory, mirror, original) => {
  for (const entry of readdirSync(directory, {withFileTypes: true})) {
    const old = join(directory, entry.name);
    if (entry.isDirectory()) { await visit(old, mirror, original); continue; }
    if (!entry.isFile() || old.length > 256) continue;
    const oldStat = lstatSync(old);
    if (oldStat.size < minimum || oldStat.size >= maximum) continue;
    const source = join(original, relative(mirror, old));
    let sourceStat;
    try { sourceStat = lstatSync(source); } catch { continue; }
    if (!sourceStat.isFile() || sourceStat.dev !== oldStat.dev || sourceStat.ino === oldStat.ino
        || sourceStat.mode !== oldStat.mode || sourceStat.size !== oldStat.size || sourceStat.mtimeMs !== oldStat.mtimeMs) continue;
    if (await hash(source) !== await hash(old)) continue;
    if (stamp(lstatSync(source)) !== stamp(sourceStat) || stamp(lstatSync(old)) !== stamp(oldStat) || (apply && held(old))) continue;
    if (apply) {
      try {
        if (!cloneTreeV1(source, temporary)) throw Error("The stock copy-on-write clone refused the verified file");
        if (stamp(lstatSync(source)) !== stamp(sourceStat) || stamp(lstatSync(old)) !== stamp(oldStat) || held(old)) continue;
        renameSync(temporary, old);
      } finally { rmSync(temporary, {force: true}); }
    }
    candidates++;
    bytes += oldStat.blocks * 512;
    if (candidates % 100 === 0) console.error(JSON.stringify({candidates, allocatedBytesBefore: bytes}));
  }
};
for (const name of ["🎓️teaching", "✏️s", "🧰️framework"]) {
  const original = resolve(name);
  const mirror = join("/Users/ueli/.rb/nest", name);
  if (realpathSync(original) !== original || realpathSync(mirror) !== mirror || statSync(original).dev !== statSync(mirror).dev || statSync(original).dev !== statSync(dirname(temporary)).dev) {
    throw Error("The authored data and old managed build copy must be physical paths on one volume");
  }
  await visit(mirror, mirror, original);
}
console.log(JSON.stringify({applied: apply, candidates, allocatedBytesBefore: bytes}));
