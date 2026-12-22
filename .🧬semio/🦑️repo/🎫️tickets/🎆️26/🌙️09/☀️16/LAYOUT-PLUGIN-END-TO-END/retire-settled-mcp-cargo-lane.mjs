import { existsSync, lstatSync, readFileSync, readdirSync, statfsSync } from "node:fs";
import { createHash } from "node:crypto";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const source = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneLiveV1, laneRestartHeldV1, removeLaneV1 } = await import(pathToFileURL(join(source, "🟦️.ts")).href);
const { laneHeldByBuildV1 } = await import(pathToFileURL(join(source, "🛡️busy/🟦️.ts")).href);
const { retainRemovedLaneV1 } = await import(pathToFileURL(join(source, "📤️retention/🟦️.ts")).href);
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const lane = "qf3ff80";
const cancelledStartup = Object.freeze({
  laneInode: 3291416n,
  laneCreatedMs: 1797800174583,
  log: "cargo-artifacts-UabSQO.log",
  logDigest: "1991f6ed38d7237701d9b181a5281cda7536638c18f56cc2d4dc038fc1c739ea",
  owners: [76967, 76969, 51072],
});
const requestedMiB = process.argv.find(arg => arg.startsWith("--required-mib="))?.split("=")[1];
const targetFreeMiB = requestedMiB === undefined ? 5120 : Number(requestedMiB);
if (!Number.isSafeInteger(targetFreeMiB) || targetFreeMiB < 5120) throw Error("At least 5120 MiB of headroom is required");
const targetFreeBytes = targetFreeMiB * 2 ** 20;
const expectedKey = "f3ff80d8111b9d101498ec220ad2769264a1f057d0ebcacdb3d89e90fe3309b9";
const paths = lanePathsV1(root, lane);
const origin = lstatSync(paths.base, { bigint: true });
const now = Date.now();
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};

function ownerExited(pid) {
  try { process.kill(pid, 0); } catch (error) { return error.code === "ESRCH"; }
  return false;
}

function settled() {
  const current = lstatSync(paths.base, { bigint: true });
  if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== origin.ino || current.dev !== origin.dev) throw Error("Lane inode changed");
  const product = JSON.parse(readFileSync(join(paths.base, "product.json"), "utf8"));
  const record = JSON.parse(readFileSync(join(paths.base, "lane.json"), "utf8"));
  if (product.key !== expectedKey || record.id !== lane || record.crates.join() !== "semio-os-mcp") throw Error("Lane identity changed");
  const logs = join(paths.base, "semio-cargo-logs");
  const cargo = readdirSync(logs).filter(name => /^cargo-artifacts-\w+\.log$/u.test(name));
  if (cargo.length === 0) throw Error("No Cargo terminal records");
  return cargo.map(name => {
    const bytes = readFileSync(join(logs, name));
    const last = bytes.toString("utf8").trimEnd().split("\n").at(-1);
    let terminal;
    if (last.startsWith('{"cargoExit":')) terminal = JSON.parse(last).cargoExit;
    if (!terminal && process.argv.includes("--cancelled-local-startup") && cargo.length === 1 &&
        current.ino === cancelledStartup.laneInode && record.createdMs === cancelledStartup.laneCreatedMs &&
        name === cancelledStartup.log && cancelledStartup.owners.every(ownerExited) &&
        createHash("sha256").update(bytes).digest("hex") === cancelledStartup.logDigest) {
      return { name, cancellation: "observed owner cancellation and process exit" };
    }
    if (!terminal || terminal.code === 0 || (!Number.isInteger(terminal.code) && typeof terminal.signal !== "string")) throw Error(`Unsettled or successful Cargo run: ${name}`);
    return { name, ...terminal };
  });
}

const terminals = settled();
const held = laneLiveV1(paths, now) || laneRestartHeldV1(root, lane, now) || Boolean(laneHeldByBuildV1(paths.base));
const before = freeBytes();
console.log(JSON.stringify({ lane, terminals, held, freeBytes: before }));
if (held || before >= targetFreeBytes || !process.argv.includes("--apply")) process.exit(held ? 2 : 0);

const removed = removeLaneV1(root, lane, "lane", Date.now(), actual => {
  settled();
  if (laneHeldByBuildV1(actual.base) || freeBytes() >= targetFreeBytes) return false;
  const conflicts = retainRemovedLaneV1(actual, error => console.error(error));
  if (conflicts.length) console.error(JSON.stringify({ conflicts }));
  return conflicts.length === 0;
});
const after = freeBytes();
console.log(JSON.stringify({ lane, removed, exists: existsSync(paths.base), freeBytes: after, recoveredBytes: after - before }));
if (!removed || existsSync(paths.base)) process.exitCode = 2;
