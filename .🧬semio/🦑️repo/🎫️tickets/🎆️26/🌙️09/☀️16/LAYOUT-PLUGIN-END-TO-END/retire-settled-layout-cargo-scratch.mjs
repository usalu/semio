import { lstatSync, readFileSync, readdirSync, statfsSync, unlinkSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const source = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { claimLaneCollectionV1, lanePathsV1, laneLiveV1, laneRestartHeldV1 } = await import(pathToFileURL(join(source, "🟦️.ts")).href);
const { laneHeldByBuildV1 } = await import(pathToFileURL(join(source, "🛡️busy/🟦️.ts")).href);
const store = "/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const root = join(store, "u");
const lane = "p729ae1";
const paths = lanePathsV1(root, lane);
const origin = lstatSync(paths.base, { bigint: true });
const directories = [join(paths.base, "prototype", "build"), join(paths.base, "wasm32-wasip2", "prototype", "build")];
const now = Date.now();
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};

function exactLane() {
  const current = lstatSync(paths.base, { bigint: true });
  if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== origin.ino || current.dev !== origin.dev) throw Error("Lane inode changed");
  const record = JSON.parse(readFileSync(join(paths.base, "lane.json"), "utf8"));
  const snapshot = JSON.parse(readFileSync(join(paths.base, "semio-snapshot-root.json"), "utf8"));
  const report = readFileSync(join(store, "components/runs/wMGSRwN/r/report.md"), "utf8");
  if (record.id !== lane || record.crates.join() !== "semio-hub-layout-component" || snapshot.root !== "/Users/ueli/.l/3f08/c/0565f6f985fc") throw Error("Lane material changed");
  if (!report.includes("## Execution failure") || !report.includes("2047 MiB free, 2048 MiB required")) throw Error("Closed compiler report required");
}

function inventory() {
  const files = [];
  const inodes = new Map();
  const pending = [...directories];
  while (pending.length) {
    const path = pending.pop();
    const stat = lstatSync(path, { bigint: true });
    if (stat.dev !== origin.dev || stat.isSymbolicLink()) throw Error(`Unowned scratch entry: ${path}`);
    if (stat.isDirectory()) {
      for (const name of readdirSync(path)) pending.push(join(path, name));
      continue;
    }
    if (!stat.isFile()) throw Error(`Non-regular scratch entry: ${path}`);
    files.push({ path, stat });
    const inode = inodes.get(stat.ino) ?? { count: 0n, stat };
    inode.count++;
    inodes.set(stat.ino, inode);
  }
  let bytes = 0n;
  for (const { count, stat } of inodes.values()) {
    if (count !== stat.nlink) throw Error(`Scratch inode ${stat.ino} has external hardlinks`);
    bytes += stat.blocks * 512n;
  }
  return { files, bytes: Number(bytes) };
}

exactLane();
const held = laneLiveV1(paths, now) || laneRestartHeldV1(root, lane, now) || Boolean(laneHeldByBuildV1(paths.base));
const before = freeBytes();
const plan = inventory();
console.log(JSON.stringify({ lane, held, freeBytes: before, files: plan.files.length, allocatedBytes: plan.bytes }));
if (held || before >= 5 * 2 ** 30 || !process.argv.includes("--apply")) process.exit(held ? 2 : 0);

const claim = claimLaneCollectionV1(root, lane, Date.now());
if (!claim) throw Error("Lane is held or was reacquired");
try {
  exactLane();
  const { files, bytes } = inventory();
  if (laneHeldByBuildV1(paths.base) || freeBytes() >= 5 * 2 ** 30) throw Error("Scratch retirement is no longer admitted");
  for (const { path, stat } of files) {
    const observed = lstatSync(path, { bigint: true });
    if (!observed.isFile() || observed.dev !== stat.dev || observed.ino !== stat.ino || observed.size !== stat.size || observed.mtimeNs !== stat.mtimeNs || observed.nlink !== stat.nlink) throw Error(`Scratch changed: ${path}`);
  }
  for (const { path } of files) unlinkSync(path);
  const after = freeBytes();
  console.log(JSON.stringify({ lane, retiredFiles: files.length, allocatedBytes: bytes, freeBytes: after, recoveredBytes: after - before }));
} finally {
  claim.release();
}
