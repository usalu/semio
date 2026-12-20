import { closeSync, existsSync, fstatSync, lstatSync, openSync, readFileSync, readSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const ticket = import.meta.dir;
const owner = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(join(owner, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, samePoolFilesystemV1 } = await import(pathToFileURL(join(owner, "🏊️pool/🟦️.ts")).href);
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const lane = "q2f5271";
const paths = lanePathsV1(root, lane);
const gateBytes = 5 * 2 ** 30;
const expectedKey = "2f5271ca936058cc541c534b4f458f78a5620704895a40d77970b558eeac725f";
const expectedCut = "00249342576e139667beaa0c43462d1c85325fb6f8cc2b54727f87a73154044a";
const attempt = readFileSync(join(ticket, "🗑️generated/layout-dec20-unpinned.log"), "utf8");
const logName = "cargo-artifacts-YtWpxQ.log";
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};

if (!existsSync(paths.base)) {
  console.log(JSON.stringify({ lane, absent: true, freeBytes: freeBytes() }));
  process.exit(0);
}
const original = lstatSync(paths.base);
if (!attempt.includes(expectedCut) || !attempt.includes(join(paths.base, "semio-cargo-logs", logName)) ||
    !attempt.includes("Cargo artifact build failed:") || !attempt.includes("error[E0433]")) {
  throw Error("The unpinned attempt does not establish a failed descriptor build");
}

function settled() {
  const current = lstatSync(paths.base);
  if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== original.ino ||
      !samePoolFilesystemV1(lstatSync(root).dev, current.dev)) return false;
  const record = JSON.parse(readFileSync(join(paths.base, "lane.json"), "utf8"));
  const product = JSON.parse(readFileSync(join(paths.base, "product.json"), "utf8"));
  if (record.id !== lane || record.crates.join() !== "semio-plugin-describe" ||
      record.usedMs !== 1797777408721 || product.key !== expectedKey) return false;
  const file = openSync(join(paths.base, "semio-cargo-logs", logName), "r");
  try {
    const size = fstatSync(file).size;
    const tail = Buffer.alloc(Math.min(size, 512));
    readSync(file, tail, 0, tail.length, size - tail.length);
    const { cargoExit } = JSON.parse(tail.toString("utf8").trimEnd().split("\n").at(-1));
    return cargoExit?.code === 101 && cargoExit.signal === null;
  } finally {
    closeSync(file);
  }
}

if (!settled()) throw Error("Expected the exact settled failed descriptor lane");
const before = freeBytes();
const held = laneRestartHeldV1(root, lane, Date.now());
console.log(JSON.stringify({ lane, held, freeBytes: before, gateBytes }));
if (held || before >= gateBytes || !process.argv.includes("--apply")) process.exit(0);
const removed = await evictIdleLanesForSpaceV1(root, {
  gateBytes,
  hostFreeBytes: freeBytes,
  eligible: id => id === lane && settled(),
}, Date.now(), (event, details) => console.log(JSON.stringify({ event, details })));
console.log(JSON.stringify({ removed, freeBytes: freeBytes(), recoveredBytes: freeBytes() - before }));
