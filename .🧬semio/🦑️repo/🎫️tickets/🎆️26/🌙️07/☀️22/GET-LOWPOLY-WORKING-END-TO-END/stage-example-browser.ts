/** 🧭️ Exercises the new Lowpoly examples and the reported editor regressions on the packaged browser candidate. */
import * as fs from "node:fs";
import { createHash, randomBytes } from "node:crypto";
import { join } from "node:path";
const ticket = import.meta.dir;
const mode = Bun.argv[3] ?? "k";
const official = mode === "official";
const packageRunId = Bun.argv[4];
if (packageRunId && !/^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u.test(packageRunId)) throw new Error("Invalid browser package run ID");
const root = ticket.split("/.🧬semio/")[0]!;
const packageRun = () => packageRunId ? JSON.parse(fs.readFileSync(join(root, ".cache/f/runs", packageRunId, "run.json"), "utf8")) as { id: string; state: string; exitCode?: number } : undefined;
const lane = official ? (Bun.argv[5] ?? "p") : mode === "surface-prototype-r" ? "r" : mode === "surface-prototype" ? "q" : mode === "prototype" ? "k" : mode;
if (!/^[a-z]$/u.test(lane) || lane === "p" && !official) throw new Error("Unknown browser candidate lane");
const candidate = join(ticket, "🗑️generated", lane);
const manifest = join(candidate, ".semio-site.json");
const verified = join(ticket, "🗑️generated", lane + "-verified.sha256");
const started = Number(Bun.argv[2]);
if (!Number.isFinite(started)) throw new Error("Missing browser build start");
for (;;) {
  const packageResult = packageRun();
  if (packageResult && (packageResult.id !== packageRunId || (packageResult.state !== "running" && (packageResult.state !== "finished" || packageResult.exitCode !== 0)))) {
    throw new Error("The coordinated prototype package did not succeed: " + packageRunId);
  }
  const candidateReady = fs.existsSync(manifest) && (!packageResult || packageResult.state === "finished");
  if (candidateReady && (!official || (fs.existsSync(verified) && fs.statSync(verified).mtimeMs >= started))) break;
  const phase = official || packageRunId ? undefined : fs.readFileSync(join(ticket, "🗑️generated/stage-lane.txt"), "utf8").split("\n").filter(line => line.startsWith("examples-resumed ")).at(-1);
  if (/EXIT [1-9]/u.test(phase ?? "")) throw new Error(phase);
  if (Date.now() - started > (official || packageRunId ? 180 : 45) * 60 * 1000) throw new Error("No Lowpoly browser package became available");
  await Bun.sleep(3000);
}
if (fs.statSync(manifest).mtimeMs < started) throw new Error("The browser package predates the current build");
const receipt = createHash("sha256").update(fs.readFileSync(manifest)).digest("hex");
if (official && fs.readFileSync(verified, "utf8").trim() !== receipt) throw new Error("The release site changed after package verification");
if (official) {
  const bundle = JSON.parse(fs.readFileSync(manifest, "utf8")) as { files: { path: string }[] };
  const assets = bundle.files.filter(file => file.path.endsWith(".js"));
  let geometryDiagnostics = false;
  for (const asset of assets) {
    if (!(await Bun.file(join(candidate, asset.path)).text()).includes("semio:world-scene-diagnostics")) continue;
    geometryDiagnostics = true;
    break;
  }
  if (!geometryDiagnostics) throw new Error("The release lacks the opt-in geometry diagnostics used by browser acceptance");
}
const env = { ...process.env, SEMIO_LANGUAGE: "en", TIMEOUT: "240" };
delete env.SEMIO_HOST_CAPACITY;
const gallery = [
  "boot", "gallery-catalogue-rendered", "gallery-concrete-forest", "gallery-concrete-forest-text", "standalone-concrete-forest",
  "gallery-forest-pavilion-gallery", "gallery-forest-pavilion-text", "gallery-forest-pavilion-archive",
  "gallery-market-square-gallery", "gallery-market-square-text", "gallery-market-square-archive",
  "catalogue-insert-forest-pavilion", "catalogue-insert-market-square", "catalogue-insert-house", "catalogue-all-examples",
];
const editor = [
  "transform-face", "transform-edge", "transform-vertex", "rotate-face", "rotate-edge", "rotate-vertices",
  "scale-face", "scale-edge", "scale-vertices", "rotate-object-geometry-pivot", "scale-face-local-frame", "touch-drag-vertex",
  "artifact-face-owner", "keyboard-granularity", "paint-tool-scope", "window-utility-scope", "layers-visible",
];
const workflow = ["modal-extrude-cancel", "io-import-staged-obj", "png-import-staged", "select-linked-across-meshes"];
const englishEditor = official ? [...editor, ...workflow] : editor;
const releaseGallery = official ? [
  ...gallery, "gallery-concrete-forest-archive", "catalogue-preview-images", "catalogue-combine-text", "catalogue-combine-archive",
] : gallery;
type Suite = [locale: "en" | "de", set: string, journeys: string[]];
const suites: Suite[] = [
  ["en", "examples", releaseGallery], ["de", "examples", releaseGallery],
  ["en", "editor", englishEditor],
  ["de", "editor", official ? englishEditor : ["paint-tool-scope", "window-utility-scope", "layers-visible"]],
];
const remainingSuites: Suite[] = [];
if (official) {
  const registry = Bun.spawnSync([process.execPath, join(ticket, "lowpoly-journeys.ts"), "--list"], { stderr: "inherit" });
  if (registry.exitCode !== 0) throw new Error("Could not read the Lowpoly browser journey registry");
  const names = registry.stdout.toString().trim().split("\n");
  if (names.some(name => !name) || new Set(names).size !== names.length) throw new Error("The browser journey registry contains empty or duplicate names");
  const priorityNames = [...releaseGallery, ...englishEditor];
  const alreadyCovered = new Set(priorityNames);
  if (alreadyCovered.size !== priorityNames.length || priorityNames.some(name => !names.includes(name))) throw new Error("The priority suites contain duplicate or unregistered journeys");
  const remaining = names.filter(name => !alreadyCovered.has(name));
  const shards = [remaining.filter((_, index) => index % 2 === 0), remaining.filter((_, index) => index % 2 === 1)];
  for (const [index, journeys] of shards.entries()) if (journeys.length) remainingSuites.push(["en", index === 0 ? "a-remaining" : "b-remaining", journeys]);
  if (remainingSuites.flatMap(([, , journeys]) => journeys).length + alreadyCovered.size !== names.length) throw new Error("The browser suites do not cover the registry exactly");
}
const runTag = randomBytes(4).toString("hex");

/** 🧵️ Each locale runs in order, and neither lane is abandoned when the other fails. */
async function runLanes(priority: Suite[], runSuite: (suite: Suite) => Promise<number>) {
  return Promise.allSettled((["en", "de"] as const).map(async locale => {
    let failed = 0;
    for (const suite of priority.filter(entry => entry[0] === locale)) failed += await runSuite(suite);
    return failed;
  }));
}

async function runSuite([locale, set, journeys]: Suite): Promise<number> {
  const id = lane + "-" + receipt.slice(0, 6) + "-" + runTag + "-" + set + "-" + locale;
  const path = join(ticket, "🗑️generated/journeys", id, locale);
  const startedAt = Date.now();
  const task = Bun.spawn(["/bin/zsh", join(ticket, "stage-journeys.sh"), id, candidate, locale, journeys.join(",")], {
    env: { ...env, BROWSER_LOCK: (env.BROWSER_LOCK ?? "browser") + "-" + locale + (set.endsWith("-remaining") ? "-" + set : "") }, stdin: "ignore", stdout: "inherit", stderr: "inherit",
  });
  const forward = () => task.kill("SIGTERM");
  process.on("SIGTERM", forward);
  let exitCode: number;
  try { exitCode = await task.exited; } finally { process.off("SIGTERM", forward); }
  const resultPath = join(path, "results.json");
  const receiptPath = join(path, "site-receipt.sha256");
  if (fs.statSync(resultPath).mtimeMs < startedAt || fs.statSync(receiptPath).mtimeMs < startedAt) throw new Error("Browser results predate the current " + set + " suite");
  const bytes = fs.readFileSync(receiptPath, "utf8").trim();
  if (bytes !== receipt) throw new Error("A browser journey used a different packaged site");
  const results: { name: string; status: string }[] = JSON.parse(fs.readFileSync(resultPath, "utf8"));
  if (results.length !== journeys.length || results.some(row => !journeys.includes(row.name))) throw new Error("Browser results do not match the exact requested " + set + " suite");
  if (journeys.some(name => name === "boot") && results.find(row => row.name === "boot")?.status !== "pass") {
    throw new Error("The browser candidate did not boot in " + locale + ". Results: " + path);
  }
  let failed = 0;
  for (const name of journeys) {
    const matches = results.filter(row => row.name === name);
    if (matches.length !== 1 || matches[0]?.status !== "pass") {
      console.error(locale, name, matches[0]?.status ?? "missing");
      failed++;
    }
  }
  if (exitCode !== 0 && failed === 0) throw new Error("Browser journey process failed in " + locale + ": " + exitCode);
  return failed;
}
const outcomes = await runLanes(suites, runSuite);
const failures = outcomes.filter((outcome): outcome is PromiseRejectedResult => outcome.status === "rejected");
let failed = outcomes.reduce((total, outcome) => total + (outcome.status === "fulfilled" ? outcome.value : 0), 0);
if (remainingSuites.length && failed === 0 && failures.length === 0) {
  const shards = await Promise.allSettled(remainingSuites.map(runSuite));
  for (const result of shards) {
    if (result.status === "fulfilled") failed += result.value;
    else failures.push(result);
  }
}
if (createHash("sha256").update(fs.readFileSync(manifest)).digest("hex") !== receipt) throw new Error("The packaged site changed during acceptance");
if (failures.length) throw new AggregateError(failures.map(failure => failure.reason), "Browser acceptance lane failed");
if (official && failed === 0) fs.writeFileSync(join(ticket, "🗑️generated", lane + "-browser.sha256"), receipt + "\n");
process.exit(failed ? 1 : 0);
