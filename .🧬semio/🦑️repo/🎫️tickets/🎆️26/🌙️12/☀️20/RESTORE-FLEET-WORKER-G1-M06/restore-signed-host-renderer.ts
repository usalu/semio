import { createHash } from "node:crypto";
import { readFileSync, writeFileSync, statSync, existsSync } from "node:fs";
import { join } from "node:path";
import { homedir } from "node:os";

const root = process.cwd();
const path = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🟦️.ts");
const store = "/Volumes/semio-store/v1/blobs";
const priorHostRevision = "615d404263668a3cfd266f0921a0297c29d81231f0e8931dcea061d232774ab8";
const reviewedLocalRevision = "45c137d2c86bc4c91313763fdc460a2b78d05c06a72eb9ebf950e1b035e237d3";
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
function verifiedBlob(expected: string): Buffer {
 const bytes = readFileSync(join(store, expected.slice(0, 2), expected));
 if (sha(bytes) !== expected) throw Error("Stored renderer hash does not match");
 return bytes;
}
function onlyLine(source: string, marker: string): string {
 const lines = source.split("\n").filter(line => line.includes(marker));
 if (lines.length !== 1) throw Error("Expected one reviewed line for " + marker);
 return lines[0]!;
}

const marker = join(root, ".cache", "f", "boot", "rebaseline.json");
const mode = process.argv[2];
const afterCatchUp = mode === "apply-after-catch-up";
const readJson = (file: string) => JSON.parse(readFileSync(file, "utf8"));
function verifyWorker(): void {
 const worker = readJson(join(root, ".cache", "f", "machine.json"));
 if (process.platform !== "darwin" || worker.originId !== "g1-m06" || !statSync(path).isFile()) throw Error("Expected the g1-m06 worker");
 if (!afterCatchUp) {
  if (readJson(marker).by !== "mesh-gate") throw Error("Expected the original protected recovery");
  return;
 }
 const attest = readJson(join("/Volumes/semio-store/v1/origins/g1-m06", "attest.json"));
 const health = readJson(join(root, ".cache", "f", "health.json"));
 const lock = readJson(join(root, ".cache", "f", "daemon.lock"));
 const service = readFileSync(join(homedir(), "Library/LaunchAgents/tech.semio.fleet.replica.plist"), "utf8");
 const now = Date.now();
 if (existsSync(marker) || attest.sync !== true || now - attest.wallMs > 180_000 ||
     health.pid !== lock.pid || now - health.wallMs > 30_000 || !service.includes("SemioFleetHost.app/Contents/MacOS/SemioFleetHost")) {
  throw Error("Expected a healthy signed daemon and a completed protected rebaseline");
 }
}
verifyWorker();
const old = readFileSync(path);
const prior = verifiedBlob(priorHostRevision).toString("utf8");
if (!verifiedBlob(reviewedLocalRevision).equals(old)) throw Error("Live renderer changed. Re-review before editing it.");
const source = old.toString("utf8");
const anchor = onlyLine(source, 'import buildPolicy from ');
const previous = onlyLine(source, 'ProgramArguments</key><array>${program.map');
const restored = source.replace(anchor, anchor + "\n" + onlyLine(prior, 'import {hostProgramV1}'))
 .replace(previous, onlyLine(prior, 'ProgramArguments</key><array>${hostProgramV1('));
const applied = mode === "apply" || afterCatchUp;
if (applied) {
 verifyWorker();
 if (!readFileSync(path).equals(old)) throw Error("Live renderer changed during review");
 writeFileSync(path, restored);
}
console.log(JSON.stringify({ previous: sha(old), restored: sha(Buffer.from(restored)), applied }));
