import { createHash } from "node:crypto";
import { existsSync, lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const owner = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(join(owner, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, samePoolFilesystemV1 } = await import(pathToFileURL(join(owner, "🏊️pool/🟦️.ts")).href);
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const lane = "q5234c7";
const paths = lanePathsV1(root, lane);
const gateBytes = 7680 * 2 ** 20;
const cut = "/Users/ueli/.l/3f08/c/ea29234497a9";
const published = resolve(".cache/b/p/m/ep/darwin/83c89c900bd51409c6b56187c6092bf9ca6c29b2e06a05ec35b433ca01b59f61");
const expected = new Map([
  ["semio-plugin-describe", "ea451d498cce1938a6783ead14b2b16fcdf3b943b68f3573b9076611693ce1d1"],
  ["compilation/receipt.json", "adb28729cfdaf885c7be7b989c185adbae3b6f529b02b4fc6f914b54cfbc3fd4"],
  ["compilation/index.json", "dff4458bbf684b33dca511518f676e6a753a9889be003444fcee06aced5374da"],
]);
const parse = path => JSON.parse(readFileSync(path, "utf8"));
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};

function publishedPin() {
  const directory = lstatSync(published);
  if (!directory.isDirectory() || directory.isSymbolicLink() || samePoolFilesystemV1(directory.dev, lstatSync(root).dev)) return false;
  const manifest = parse(join(published, ".semio-artifact.json"));
  for (const [name, digest] of expected) {
    const path = join(published, name);
    if (!manifest.files.includes(name) || !lstatSync(path).isFile() ||
        createHash("sha256").update(readFileSync(path)).digest("hex") !== digest) return false;
  }
  const receipt = parse(join(published, "compilation/receipt.json"));
  const index = parse(join(published, "compilation/index.json"));
  return manifest.owner.endsWith("/Cargo.toml:descriptor-emitter") &&
    receipt.cwd === cut && receipt.status === 0 && !receipt.cancelled &&
    index.receipt.sha256 === expected.get("compilation/receipt.json");
}

if (!publishedPin()) throw Error("The verified descriptor pin must exist on its separate product filesystem");
if (!existsSync(paths.base)) {
  console.log(JSON.stringify({ lane, absent: true, freeBytes: freeBytes() }));
  process.exit(0);
}
const original = lstatSync(paths.base);
function settled() {
  const current = lstatSync(paths.base);
  if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== original.ino ||
      !samePoolFilesystemV1(lstatSync(root).dev, current.dev)) return false;
  const metadata = parse(join(paths.base, "lane.json"));
  const product = parse(join(paths.base, "product.json"));
  const log = readFileSync(join(paths.base, "semio-cargo-logs", "cargo-artifacts-tQ5QJh.log"), "utf8");
  const { cargoExit } = JSON.parse(log.trimEnd().split("\n").at(-1));
  return metadata.id === lane && metadata.crates.join() === "semio-plugin-describe" &&
    metadata.usedMs === 1797779553277 && product.key === "5234c79a8b437f760eaa276952bc32bfad09b04b511fd72b5db482bd83844b03" &&
    cargoExit?.code === 0 && cargoExit.signal === null;
}

if (!settled()) throw Error("The exact settled descriptor compiler scratch is required");
const before = freeBytes();
const held = laneRestartHeldV1(root, lane, Date.now());
console.log(JSON.stringify({ lane, held, freeBytes: before, gateBytes }));
if (held || before >= gateBytes || !process.argv.includes("--apply")) process.exit(0);
const removed = await evictIdleLanesForSpaceV1(root, {
  gateBytes,
  hostFreeBytes: freeBytes,
  eligible: id => id === lane && publishedPin() && settled(),
}, Date.now(), (event, details) => console.log(JSON.stringify({ event, details })));
if (!publishedPin()) throw Error("The descriptor pin did not survive scratch retirement");
console.log(JSON.stringify({ removed, freeBytes: freeBytes(), recoveredBytes: freeBytes() - before }));
