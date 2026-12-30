/** 🏃 Opens and verifies the scoped native Play fallback after its live entry point can load. */
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout } from "node:timers/promises";

const ticket = dirname(fileURLToPath(import.meta.url));
const cwd = resolve(ticket, "../../../../../../..");
const url = "http://127.0.0.1:6033";
const env: NodeJS.ProcessEnv = { ...process.env, CARGO_BUILD_JOBS: "1", SEMIO_LANGUAGE: "en", SEMIO_TECH_PLAY_PORT: new URL(url).port };
delete env.SEMIO_HOST_CAPACITY;
delete env.SEMIO_RUN_ID;
delete env.SEMIO_RUN_DIRECTORY;
const signal = new AbortController();
process.once("SIGINT", () => signal.abort());
process.once("SIGTERM", () => signal.abort());
const deadline = Date.parse("2026-12-27T14:00:00+01:00");
const target = "@semio-tech/semio-tech-play:serve-changed";
const editor = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
const run = process.env.SEMIO_ARCHITECT_PROOF_NAME ?? `architect-proof-${Date.now().toString(36)}`;
let attempt = 0;

async function start(name: string) {
  const remaining = Math.floor((deadline - Date.now()) / 1000);
  assert.ok(remaining > 0, "The local Architect proof did not reach readiness before 14:00.");
  console.log(`Starting the supervised Architect preview ${name}.`);
  const serve = Bun.spawn([
    "repo", "--tool=semio", "serve", "start", target, `--name=${name}`,
    "--wait-ready", `--timeout=${remaining}`, `--first-log-timeout=${remaining}`, "--", "--changed", editor,
  ], { cwd, env, stdout: "inherit", stderr: "inherit", signal: signal.signal });
  const exit = await serve.exited;
  if (exit === 0 || signal.signal.aborted) return exit;
  for (let probe = 0; probe < 5; probe++) {
    const status = Bun.spawn(["repo", "serve", "status", name, "--json"], { cwd, env, stdout: "pipe", stderr: "inherit", signal: signal.signal });
    const result = await new Response(status.stdout).text();
    await status.exited;
    let service: { name?: string; phase?: string } | undefined;
    try { service = JSON.parse(result); } catch {}
    if (service?.name === name) {
      if (!["starting", "building", "ready"].includes(service.phase ?? "")) return exit;
      const remainingWait = Math.floor((deadline - Date.now()) / 1000);
      if (remainingWait <= 0) return exit;
      console.log(`Reattaching to the existing supervised Architect preview ${name}.`);
      const wait = Bun.spawn(["repo", "serve", "wait", name, `--timeout=${remainingWait}`], {
        cwd, env, stdout: "inherit", stderr: "inherit", signal: signal.signal,
      });
      return wait.exited;
    }
    await setTimeout(1_000, undefined, { signal: signal.signal });
  }
  return exit;
}

async function serveLog(name: string) {
  const child = Bun.spawn(["repo", "serve", "logs", name, "--tail=60"], { cwd, env, stdout: "pipe", stderr: "inherit", signal: signal.signal });
  const [lines, exit] = await Promise.all([new Response(child.stdout).text(), child.exited]);
  assert.equal(exit, 0, "The repo-supervised Play log is unavailable.");
  return lines;
}

function livePath(path: string) {
  const parts = path.split(sep);
  const projection = parts.findIndex((part, index) => part === "s" && /^(repo(?:-[0-9]+)?|retry-[a-f0-9]{16})$/.test(parts[index + 1] ?? ""));
  const fromRoot = projection < 0 ? relative(cwd, path) : parts.slice(projection + 2).join(sep);
  return !fromRoot || fromRoot === ".." || fromRoot.startsWith(".." + sep) || isAbsolute(fromRoot) ? undefined : fromRoot;
}

function removedImport(importer: string | undefined, target: string): boolean {
  if (!importer || !isAbsolute(importer)) return false;
  const live = livePath(importer);
  if (!live) return false;
  const relativePath = relative(dirname(importer), target).split(sep).join("/");
  const specifier = relativePath.startsWith(".") ? relativePath : "./" + relativePath;
  try {
    return readFileSync(importer, "utf8").includes(specifier) && !readFileSync(resolve(cwd, live), "utf8").includes(specifier);
  } catch {
    return false;
  }
}

const retriedImports = new Set<string>();
let retriedSnapshotParent = false;
for (;;) {
  const name = `${run}-${++attempt}`;
  if (await start(name) === 0) break;
  const log = await serveLog(name);
  if (!retriedSnapshotParent && log.includes("The source snapshot is behind the working tree") &&
      log.includes("Nested Original process envelope must preserve its actual parent")) {
    retriedSnapshotParent = true;
    console.log("The planning snapshot changed during capture. Starting a fresh supervised run.");
    continue;
  }
  const missing = [...log.matchAll(/Cannot find module ['"]([^'"]+)['"]/gi)].at(-1)?.[1];
  if (!missing || !isAbsolute(missing)) throw new Error(log.trim() || "The Architect fallback failed.");
  const fromRoot = livePath(missing);
  if (!fromRoot) throw new Error(log.trim() || "The Architect fallback failed.");
  const path = resolve(cwd, fromRoot);
  const oldImporter = log.split("\n").findLast(line => line.includes(missing))
    ?.match(/the source (.+?) of its owner cannot be loaded/u)?.[1];

  if (retriedImports.has(fromRoot)) throw new Error(log.trim() || "The fallback still cannot load a present source.");
  retriedImports.add(fromRoot);
  const repaired = () => existsSync(path) || removedImport(oldImporter, missing);
  if (!repaired()) console.log("Waiting for the managed Play source dependency " + fromRoot);
  while (!repaired() && Date.now() < deadline) await setTimeout(15_000, undefined, { signal: signal.signal });
}

const gate = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", "run",
  join(ticket, "verify-programming-live-proof.ts"), url,
], { cwd, env, stdout: "inherit", stderr: "inherit", signal: signal.signal });
assert.equal(await gate.exited, 0, "The local Architect proof did not pass its interactive browser gate.");
console.log(`Architect local proof verified at ${url}/#architect`);
