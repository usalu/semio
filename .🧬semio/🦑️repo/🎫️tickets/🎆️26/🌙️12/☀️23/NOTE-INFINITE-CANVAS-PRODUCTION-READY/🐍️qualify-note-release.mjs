import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { browserMatrixProblems, coldEditorProblems, releaseBrowserMatrixFile, releaseColdEditorFile, releaseEvidenceDirectory, releaseJourneys, releaseProblems, releaseUrl } from "./📦️site-evidence.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";
import { createReleasePreviewServer } from "./📦️release-preview-server.mjs";
import { verifySiteInventory } from "./📦️site-deploy.mjs";

const root = process.cwd(), ticket = dirname(fileURLToPath(import.meta.url)), generated = join(ticket, "🗑️generated");
const wasm = join(generated, "wasm", "release-local-cache-capture.json");
const emitter = join(generated, "wasm", "describe-qualified-local-cache-capture.json");
const site = join(generated, "site"), lock = join(generated, "release-qualification-monitor.lock");
const script = name => join(ticket, name);
const steps = [
  ["stage", ["tools", "exec", "--light", "bun", "--", script("🐍️stage-note-component.ts"), "release", "--capture", wasm, "--emitter-capture", emitter]],
  ["activate", ["tools", "exec", "--light", "bun", "--", script("🐍️activate-note-native.ts"), "release"]],
  ["build", ["tools", "exec", "--light", "node", "--", "--max-old-space-size=2700", "--experimental-transform-types", script("🐍️build-note-site.ts"), "build", "release"]],
  ...["🐍️journeys.mjs", "🐍️browser-matrix.mjs", "🐍️cold-editor-transfer.mjs"].map((name, index) => [name, ["capacity", "run", "--memory=2048", "--", "repo", "tools", "exec", "--light", "node", "--", script("🐍️qualified-browser-run.mjs"), String(index)]]),
];
const flags = process.argv.slice(2);
if (new Set(flags).size !== flags.length || flags.some(flag => !["--plan", "--stage-pages"].includes(flag))) {
  throw new Error("usage: qualify-note-release.mjs [--plan] [--stage-pages]");
}
const stagePages = flags.includes("--stage-pages");
const publicationStep = artifact => ["stage Pages", ["tools", "exec", "--light", "node", "--", "--experimental-transform-types", script("🐍️build-note-site.ts"), "publish", artifact]];
if (flags.includes("--plan")) {
  console.log(JSON.stringify({ wasm, emitter, site, releaseUrl, steps: stagePages ? [...steps, publicationStep("<qualified-artifact>")] : steps, publication: stagePages }, null, 2));
  process.exit(0);
}
if (!existsSync(join(root, "🧰️framework"))) throw new Error("run from the repository root");
mkdirSync(generated, { recursive: true });
try { mkdirSync(lock); } catch { throw new Error(`another qualification owns ${lock}; inspect its owner before removing it`); }
const legacyLog = join(generated, "release-qualification-watch.log");
let server;
const repo = process.platform === "win32" ? "repo.exe" : "repo";
const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_REPO_SELF_REINSTALL: "off", SEMIO_PLUGIN: "note", SEMIO_RENDERER: "react", SEMIO_VITE_HMR: "0", SEMIO_PROBE_URL: releaseUrl };
function legacyWatcherRunning() {
  if (!existsSync(legacyLog)) return false;
  const match = /output and log are kept on this machine in (.+?) \/ Lauf /u.exec(readFileSync(legacyLog, "utf8"));
  if (!match) throw new Error("cannot identify the previous qualification watcher; inspect it before proceeding");
  const metadata = join(match[1], "run.json");
  if (!existsSync(metadata)) throw new Error("cannot verify previous watcher retirement; inspect its run record");
  const run = JSON.parse(readFileSync(metadata, "utf8"));
  if (run.state !== "running") return false;
  try { process.kill(run.pid, 0); return true; } catch (error) { if (error.code === "ESRCH") return false; throw error; }
}
function capture(path) {
  const bytes = readFileSync(path), value = JSON.parse(bytes);
  if (value.schema !== "semio.cargo.capture/v1" || value.exit?.status !== 0 || !value.receipt) throw new Error(`failed or incomplete capture: ${path} (status ${value.exit?.status})`);
  const receipt = readFileSync(resolve(root, value.receipt.path));
  if (digest(receipt) !== value.receipt.sha256) throw new Error(`capture receipt digest mismatch: ${path}`);
  return { captureDigest: digest(bytes), receiptDigest: digest(receipt), receipt: receipt.toString("utf8") };
}
async function run(name, args) {
  console.log(`Starting ${name}`);
  await new Promise((ok, fail) => {
    const child = spawn(repo, args, { cwd: root, env, stdio: "inherit" });
    child.once("error", fail);
    child.once("exit", (code, signal) => code === 0 ? ok() : fail(new Error(`${name} failed: ${signal ?? code}`)));
  });
}
async function freshness(expected) {
  const current = [capture(wasm), capture(emitter)];
  if (current.some((item, index) => item.captureDigest !== expected[index].captureDigest || item.receiptDigest !== expected[index].receiptDigest)) throw new Error("capture changed during qualification");
  const { provenanceOf, capturedEmitter } = await import("./🐍️stage-note-component.ts");
  const sources = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts"));
  const { provenance } = provenanceOf(current[0].receipt, root, "release");
  const stale = [...provenance.sources].filter(([path, hash]) => sources.liveSourceSha256V1(root, path) !== hash).map(([path]) => path);
  if (stale.length) throw new Error(`WASI capture has ${stale.length} stale sources: ${stale.slice(0, 5).join(", ")}`);
  await capturedEmitter(emitter, process.platform === "win32" ? "semio-plugin-describe.exe" : "semio-plugin-describe", new AbortController().signal);
}
async function serve() {
  server = createReleasePreviewServer(site);
  await new Promise((ok, fail) => { server.once("error", fail); server.listen(6081, "127.0.0.1", ok); });
}
try {
  if (legacyWatcherRunning()) throw new Error("previous qualification watcher is still running");
  while (!existsSync(wasm) || !existsSync(emitter)) {
    for (const path of [wasm, emitter]) if (existsSync(path)) capture(path);
    console.log("Waiting for both capture files");
    await new Promise(ok => setTimeout(ok, 30000));
  }
  const captured = [capture(wasm), capture(emitter)];
  await freshness(captured);
  for (const [name, args] of steps.slice(0, 3)) await run(name, args);
  await freshness(captured);
  await serve();
  const revision = releaseBrowserRevision();
  for (const [name, args] of steps.slice(3)) await run(name, args);
  await freshness(captured);
  const identity = verifySiteInventory(site, "release");
  const dir = join(generated, releaseEvidenceDirectory);
  const reports = existsSync(dir) ? readdirSync(dir).map(name => join(dir, name, "report.json")).filter(existsSync).map(path => JSON.parse(readFileSync(path, "utf8"))) : [];
  const read = path => existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : null;
  if (revision !== releaseBrowserRevision()) throw new Error("Browser harness changed during release qualification");
  const problems = [...releaseProblems(identity.artifact, releaseJourneys, reports, revision), ...browserMatrixProblems(identity.artifact, read(join(generated, releaseBrowserMatrixFile)), revision), ...coldEditorProblems(identity.artifact, read(join(generated, releaseColdEditorFile)), revision)];
  if (problems.length) throw new Error(problems.join("\n"));
  if (stagePages) {
    await freshness(captured);
    await run(...publicationStep(identity.artifact));
    console.log(`Staged qualified release ${identity.artifact} in the Pages checkout.`);
  } else console.log(`Qualified release ${identity.artifact}; no publication was performed.`);
} finally {
  if (server) await new Promise(ok => server.close(ok));
  rmSync(lock, { recursive: true, force: true });
}
