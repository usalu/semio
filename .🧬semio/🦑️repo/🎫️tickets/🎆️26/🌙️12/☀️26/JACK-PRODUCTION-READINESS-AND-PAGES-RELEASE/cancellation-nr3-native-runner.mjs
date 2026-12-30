import { createHash } from "node:crypto";
import { createReadStream, createWriteStream } from "node:fs";
import { createInterface } from "node:readline";
import { readFile, readdir, stat } from "node:fs/promises";
import { spawn } from "node:child_process";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { finished } from "node:stream/promises";
import { strict as assert } from "node:assert";
import { verifyFrameworkLiveEvidence } from "./framework-live-evidence-nr3.mjs";

const root = process.cwd();
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
const args = process.argv.slice(2);
const stageId = ["--stage=c7", "--stage=c8", "--stage=c9", "--stage=c10", "--stage=nr3"].includes(args[0]) ? args.shift().slice("--stage=".length) : "c6";
const currentLockCut = args[0] === "--current-lock-cut";
if (currentLockCut) {
  assert(["c9", "c10", "nr3"].includes(stageId), "This source stage cannot use a reconciled live lock");
  args.shift();
}
const verifiedLiveLock = args[0] === "--verified-live-lock";
if (verifiedLiveLock) {
  assert(currentLockCut && stageId === "nr3");
  args.shift();
}
const stage = join(generated, stageId);
const receiptPath = join(generated, "cancellation-" + stageId + "-receipt.json");
const receiptBytes = await readFile(receiptPath);
const receipt = JSON.parse(receiptBytes);
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const hash = async path => sha(await readFile(path));
const sourceCut = stageId === "nr3" ? {
  manifest: "c992eecf4701e5a6a5d0ac91a97627fce647bb7698fac2b3c874bcb8c900c971",
  receipt: "8635686d8d9d53d7eeb1a99e5f5563387ae0a5ddf16c20e2eb20bdbbcd15544e",
} : undefined;
if (sourceCut) {
  assert(currentLockCut, "The reconciled cancellation source requires the current lock cut");
  assert.equal(sha(receiptBytes), sourceCut.receipt);
}
const liveLockCut = currentLockCut ? Object.fromEntries(await Promise.all(["🧰️framework/Cargo.lock","Cargo.lock"].map(async path => [path,await hash(join(root,path))]))) : undefined;
if (liveLockCut) console.log(JSON.stringify({stage:stageId,liveLockCut}));
const ownership = {
  "🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/Cargo.toml": [
    'name = "original-worker-turn"', 'path = "../../🎟️turn/🧪️tests/🦀️.rs"',
  ],
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/📦️packages/🦀️rust/Cargo.toml": [
    'name = "semio-plugin-tests-09-2"', 'path = "../../🦀️.rs"',
  ],
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/🦀️.rs": [
    'pub mod plugin_builder_contract_tests_5;', '🔬️plugin-runtime-plugin-builder-contract-part-5/🦀️.rs',
  ],
  "🧰️framework/🔨️modules/⏳️async/✨️macros/🦀️.rs": [
    "fn expand_async_test(", "#[#test_attribute]", "#vis fn #ident()",
  ],
};
const ownerPins = {};
for (const [path, anchors] of Object.entries(ownership)) {
  const data = await readFile(join(root, path), "utf8");
  for (const anchor of anchors) assert.equal(data.split(anchor).length, 2, path + ": " + anchor);
  ownerPins[path] = sha(data);
}
const workerName = "scoped_lease_cancellation_reaches_exact_worker_without_poisoning_sibling";
const mountedName = "plugin_builder_contract_tests_5::mounted_cancellation_laws::mounted_cancelled_lease_delivers_its_physical_receipt_and_restores_caller";
const workerManifest = "🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/Cargo.toml";
const mountedManifest = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/📦️packages/🦀️rust/Cargo.toml";
const workerFile = Object.keys(receipt.files).find(path => path.includes("🎟️turn/🧪️tests/🦀️.rs"));
const mountedRoot = Object.keys(receipt.files).find(path => path.includes("🔬️plugin-runtime-plugin-builder-contract-part-5/🦀️.rs"));
const mountedFile = Object.keys(receipt.files).find(path => path.includes("🔬️mounted-cancellation/🦀️.rs"));
assert(workerFile && mountedRoot && mountedFile);
const expectOnce = (text, anchor) => assert.equal(text.split(anchor).length, 2, anchor);
expectOnce(await readFile(join(stage, workerFile), "utf8"), "#[test]\nfn " + workerName + "()");
expectOnce(await readFile(join(stage, mountedRoot), "utf8"), 'mod mounted_cancellation_laws { include!("../🔬️mounted-cancellation/🦀️.rs"); }');
expectOnce(await readFile(join(stage, mountedFile), "utf8"), "#[semio_framework_async_macros::async_test]\nasync fn " + mountedName.split("::").at(-1) + "()");
async function files(dir) {
  const result = [];
  for (const entry of await readdir(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) result.push(...await files(path));
    else { assert(entry.isFile(), path); result.push(relative(stage, path).replaceAll("\\", "/")); }
  }
  return result.sort();
}
async function verify() {
  assert.equal(receipt.stage, stageId);
  const metadataBytes = await readFile(join(stage, "stage.json"));
  if (sourceCut) {
    assert.equal(sha(metadataBytes), sourceCut.manifest);
    assert.equal(await hash(receiptPath), sourceCut.receipt);
  }
  const metadata = JSON.parse(metadataBytes);
  assert.equal(metadata.id, stageId);
  const lock = "🧰️framework/Cargo.lock";
  if (stageId === "c8" || stageId === "c9" || stageId === "c10" || stageId === "nr3") {
    assert.deepEqual(receipt.liveLock, { path: lock, sha256: (stageId === "c10" || stageId === "nr3") ? "f5975018797943c532a471906cdb1866588a15a6d82e132857942fa35f04a278" : stageId === "c9" ? "033c3985464a60bd9cc8e2616f8f492ad0e7e15e617ce7b8e21d400f571ff1ee" : "67deebf851b97a2067decb9a44b18182763075efc683b4e3badfb1c87b0591f9" });
    assert.equal(await hash(join(root, lock)), liveLockCut?.[lock] ?? receipt.liveLock.sha256, "pinned live framework lock");
    assert(!Object.hasOwn(receipt.live, lock) && !Object.hasOwn(receipt.files, "tree/" + lock));
  }
  if (liveLockCut) for (const [path, expected] of Object.entries(liveLockCut)) {
    assert.equal(await hash(join(root,path)), expected, "captured live lock " + path);
  }
  assert.deepEqual(metadata.bases, receipt.live);
  assert.deepEqual(metadata.deletes, []);
  for (const [path, expected] of Object.entries(receipt.live)) {
    assert.equal(await hash(join(root, path)), expected, "live base " + path);
    assert.equal(await hash(join(stage, "base", expected)), expected, "stage base " + path);
  }
  for (const [path, expected] of Object.entries(receipt.files)) assert.equal(await hash(join(stage, path)), expected, "candidate " + path);
  for (const [path, expected] of Object.entries(ownerPins)) assert.equal(await hash(join(root, path)), expected, "owner " + path);
  const expectedFiles = [...Object.keys(receipt.files), ...new Set(Object.values(receipt.live).map(h => "base/" + h)), "stage.json"].sort();
  assert.deepEqual(await files(stage), expectedFiles, "unexpected or missing stage files");
}
await verify();
async function validateTranscript(label, name, lines) {
  let passed=0, summaries=0;
  for await (const line of lines) {
    if (line.trim() === "test " + name + " ... ok") passed++;
    if (/^test result: ok\. 1 passed; 0 failed; 0 ignored;/u.test(line.trim())) summaries++;
  }
  assert.equal(passed, 1, label + ": exact test did not pass exactly once");
  assert.equal(summaries, 1, label + ": missing one-test successful summary");
}
await validateTranscript("self-check", workerName, ["test " + workerName + " ... ok", "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out"]);
await assert.rejects(validateTranscript("self-check", workerName, ["test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out"]));
const liveEvidence = verifiedLiveLock ? await verifyFrameworkLiveEvidence(root, ticket, liveLockCut) : undefined;
if (liveEvidence) console.log(JSON.stringify({ stage: stageId, liveEvidence }));
if (args.length === 0 || (args.length === 1 && args[0] === "--check")) {
  console.log(JSON.stringify({ stage: stageId, custody: "verified", ownerPins, workerName, mountedName, sourceCut }));
  process.exit(0);
}
const [action, store = "--store=isolated"] = args;
assert(args.length <= 2 && ["--run", "--run-worker", "--check-lock"].includes(action) && ["--store=isolated", "--store=shared"].includes(store),
  "usage: repo tools exec --light node -- <runner> [--stage=c7|--stage=c8|--stage=c9|--stage=c10|--stage=nr3] [--check|--check-lock|--run|--run-worker] [--store=isolated|--store=shared]");
const frameworkReceipt = join(generated,"nu-framework-landed.json");
const frameworkLock = "🧰️framework/Cargo.lock";
async function verifyFrameworkReceipt() {
  if (!sourceCut) return;
  if (verifiedLiveLock) {
    assert.deepEqual(await verifyFrameworkLiveEvidence(root, ticket, liveLockCut), liveEvidence);
    return;
  }
  const record = JSON.parse(await readFile(frameworkReceipt,"utf8"));
  assert.equal(record.schema,"semio.jack.framework-lock-stage/v1");
  assert.equal(record.landed,true);
  assert.equal(record.candidate,liveLockCut[frameworkLock],"The reconciled framework lock is not the landed candidate");
}
await verifyFrameworkReceipt();
async function test(label, manifest, pkg, target, name, extra = []) {
  await verify();
  const lockCheck = action === "--check-lock";
  const cargo = lockCheck
    ? ["tree", "--offline", "--locked", "--manifest-path", manifest, "-p", pkg, ...extra, "--depth", "1"]
    : ["test", "--locked", "--jobs", "1", "--manifest-path", manifest, "-p", pkg, ...extra, ...target, name, "--", "--exact", "--color", "never"];
  const args = ["stage", "cargo", stage, store, "--configuration=prototype", "--language=en", "--", ...cargo];
  const logPath = join(generated, stageId + "-" + label + "-" + (lockCheck ? "lock-" : "") + Date.now() + ".log");
  const log = createWriteStream(logPath, { flags: "wx" });
  const child = spawn("repo", args, { cwd: root, stdio: ["ignore", "pipe", "pipe"] });
  const interrupt = () => child.kill("SIGINT");
  const terminate = () => child.kill("SIGTERM");
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", terminate);
  for (const stream of [child.stdout,child.stderr]) {
    stream.pipe(log,{end:false});
    stream.pipe(process.stdout,{end:false});
  }
  let exit;
  try {
    exit = await new Promise((resolveExit, reject) => {
      child.once("error", reject);
      child.once("close", (code, signal) => resolveExit({ code, signal }));
    });
  } finally {
    process.removeListener("SIGINT", interrupt);
    process.removeListener("SIGTERM", terminate);
    log.end();
    await finished(log);
  }
  await verify();
  assert.equal(exit.signal, null, label + ": terminated by signal");
  assert.equal(exit.code, 0, label + ": repo command failed");
  const lines = createInterface({input:createReadStream(logPath),crlfDelay:Infinity});
  if (lockCheck) {
    let found=false;
    for await (const line of lines) { if(line.startsWith(pkg+" v"))found=true; }
    assert(found,label+": resolved package root is missing");
  } else {
    await validateTranscript(label,name,lines);
  }
  console.log(JSON.stringify({ label, test: lockCheck ? "offline-locked-resolution" : name, log: logPath, status: "passed" }));
}
await test("worker", workerManifest, "semio-framework-job-worker", ["--test", "original-worker-turn"], workerName, ["--features", "testkit"]);
if(action === "--run" || action === "--check-lock") await test("mounted", mountedManifest, "semio-plugin-tests-09-2", ["--lib"], mountedName);

if (sourceCut && action === "--run") {
  await verifyFrameworkReceipt();
  console.log(JSON.stringify({stage:stageId,nativeSourceCut:sourceCut,liveLockCut,tests:[workerName,mountedName]}));
}
