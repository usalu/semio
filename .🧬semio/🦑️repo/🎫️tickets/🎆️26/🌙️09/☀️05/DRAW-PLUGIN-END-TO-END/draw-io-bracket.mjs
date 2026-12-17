/** 🧾️ Strictly prepares, serves and brackets standalone and attached Draw IO probes around one pinned component. */
import { createHash } from "node:crypto";
import { drawAcceptanceMatrixComplete } from "./draw-acceptance-matrix.ts";
import { verifyDrawHead } from "./draw-browser-head-verify.ts";
import { drawBrowserPaths, verifyDrawCutPublication, verifyDrawCutServer } from "./draw-browser-paths.ts";
import { repoCacheDirectory } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🟦️.ts";
import { readComponentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { readFile, writeFile } from "node:fs/promises";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
const [run, pin, only = "export-png-tiny,export-png-default,export-pdf", sourceMode] = process.argv.slice(2);
if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(run ?? "") || !/^[0-9a-f]{64}$/.test(pin ?? "")) throw Error("Expected run slug and exact component SHA");
if (sourceMode !== undefined && sourceMode !== "--strict") throw Error("Expected --strict source mode");
const requireCurrentSource = sourceMode === "--strict";
const emitterPin = process.env.IO28_EMITTER_PIN;
if (emitterPin !== undefined && (!requireCurrentSource || !/^(?:[0-9a-f]{64}:){2}[0-9a-f]{64}$/.test(emitterPin))) {
  throw Error("Emitter verification requires --strict and the exact binary, receipt, and index SHA-256 pin");
}
const port = process.env.S_OS_PORT ?? "6064";
if (!/^[1-9]\d{3,4}$/.test(port) || Number(port) < 1024 || Number(port) > 65535) throw Error("Expected S_OS_PORT between 1024 and 65535");
const existingStrictLog = process.env.IO28_EXISTING_STRICT_LOG;
if (existingStrictLog !== undefined && (!requireCurrentSource || process.env.S_OS_PORT === undefined || !/^[a-z0-9]+(?:-[a-z0-9]+)*\.log$/.test(existingStrictLog))) {
  throw Error("Existing server verification requires --strict, an explicit port, and a generated log filename");
}
const sourceCut = process.env.IO28_SOURCE_CUT;
if (sourceCut !== undefined && (!requireCurrentSource || existingStrictLog === undefined || !/^[0-9a-f]{64}$/.test(sourceCut))) throw Error("Source-cut verification requires --strict, an exact digest, and the existing owned server log");
const origin = `http://127.0.0.1:${port}/`;
const root = process.cwd(), ticket = dirname(fileURLToPath(import.meta.url)), generated = join(ticket, "🗑️generated");
const moduleDir = drawBrowserPaths(root, sourceCut).modules;
const reportPath = join(generated, `bracket-${run}.json`), report = { run, pin, origin, requireCurrentSource, existingStrictLog, sourceCut, emitterPin, status: "running", stages: [], checkpoints: [], probes: [], journeys: [] };
const save = (flag = "w") => writeFile(reportPath, JSON.stringify(report, null, 2) + "\n", { flag });
await save("wx");
const env = { ...process.env, DRAW_NATIVE_BUILD_MODE: "prototype", SEMIO_OFFLOAD: "never", SEMIO_VITE_HMR: "0", S_OS_PORT: port }; delete env.SEMIO_DEV_STALE_COMPONENT_POLICY;
env.PLAYWRIGHT_BROWSERS_PATH ??= repoCacheDirectory(root, "tools", "ms-playwright");
const tool = ["tools", "exec", "--light", "bun", "--"], launcher = join(ticket, "draw-native-dev.ts");
const dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts", plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/📜️script.ts";
let serve, child, cutServer; const stop = () => { child?.kill("SIGTERM"); serve?.kill("SIGTERM"); }; process.once("SIGINT", stop); process.once("SIGTERM", stop);
async function invoke(args, environment = env) {
  child = Bun.spawn(["repo", ...args], { cwd: root, env: environment, stdout: "pipe", stderr: "pipe" });
  const [out, err, code] = await Promise.all([new Response(child.stdout).text(), new Response(child.stderr).text(), child.exited]); child = undefined;
  return { code, out, err };
}
async function stage(name, target, args, environment = env) {
  const stageId = `${name}-${run}`, result = await invoke([...tool, launcher, generated, stageId, target, ...args], environment);
  let log = ""; try { log = await readFile(join(generated, `draw-native-${stageId}.log`), "utf8"); } catch {}
  report.stages.push({ name, code: result.code, detail: log.slice(-4000) || result.err.slice(-4000) }); await save(); return { ...result, log };
}
async function drift() {
  const sources = JSON.parse(await readFile(join(moduleDir, "🧾️sources.json"), "utf8")), changed = [];
  for (const [path, recorded] of sources.rows) {
    let live = null; try { live = createHash("sha256").update(await readFile(join(root, path))).digest("hex"); } catch {}
    if (live !== recorded) changed.push({ path, recorded, live });
  }
  return changed;
}
const receiptUrl = new URL(["🔌️plugin-modules", "🖍️draw", "🧾️receipt.json"].map(encodeURIComponent).join("/"), origin);
function verifyCurrentSource(name, model) {
  if (requireCurrentSource) {
    for (const [label, directory] of [["browser", moduleDir], ["model", model]]) {
      const verdict = readComponentSourceVerdictV1(directory, root);
      if (verdict.kind !== "current") throw Error(`strict Draw ${label} source check failed at ${name}: ${verdict.kind}`);
    }
  }
}
async function checkpoint(name, model, baseline) {
  verifyCurrentSource(name, model);
  const head = await verifyDrawHead(pin, sourceCut); if (resolve(head.model) !== resolve(model) || (report.head && head.generation !== report.head.generation)) throw Error("active Draw model head changed");
  if (sourceCut) {
    if (!cutServer) throw Error("Draw source-cut server identity missing");
    verifyDrawCutServer(root, sourceCut, cutServer.owner, cutServer.origin, cutServer);
    await verifyDrawCutPublication(root, sourceCut, head);
  }
  const verify = await invoke([...tool, join(ticket, "verify-published-draw-receipt.ts"), model, moduleDir, ...(emitterPin ? [emitterPin] : [])]);
  if (verify.code !== 0) throw Error(`model verification failed: ${verify.err.slice(-1000)}`);
  const modelProof = JSON.parse(verify.out.trim().split("\n").at(-1)); if (modelProof.sha !== pin) throw Error("model pin changed");
  const response = await fetch(receiptUrl, { cache: "no-store", signal: AbortSignal.timeout(15000) }); if (!response.ok) throw Error(`receipt HTTP ${response.status}`);
  const served = await response.json(); if (served.wasmSha256 !== pin || served.semanticDescriptorSha256 !== modelProof.semantic) throw Error("served receipt changed");
  if (requireCurrentSource && served.sourceTreeDigest !== head.sourceTreeDigest) throw Error("served receipt differs from the current source identity");
  const cores = await invoke(["tools", "exec", "--light", "python", "--", join(ticket, "verify-served-draw-cores-25.py"), origin, moduleDir]); if (cores.code !== 0) throw Error(`core verification failed: ${cores.err.slice(-1000)}`);
  const lines = cores.out.trim().split("\n").filter(line => /^\S+\.wasm \d+ [a-f0-9]{64}$/.test(line)); if (lines.length !== 3 || (baseline && JSON.stringify(lines) !== JSON.stringify(baseline))) throw Error("served core identities missing or changed");
  report.checkpoints.push({ name, at: new Date().toISOString(), head, emitter: modelProof.emitter, served: { wasmSha256: served.wasmSha256, semanticDescriptorSha256: served.semanticDescriptorSha256, sourceTreeDigest: served.sourceTreeDigest }, cores: lines }); await save(); return lines;
}
async function prepareOwnedServer() {
  if ((await stage("support", plugin, ["support"])).code !== 0) throw Error("support failed");
  const strict = await stage("prepare", dev, ["prepare", "draw", "react", "prototype"]); let selectedEnv = env;
  if (requireCurrentSource && strict.code !== 0) throw Error("strict Draw preparation failed");
  if (strict.code !== 0) { if (!/Host component draw is stale/.test(strict.log)) throw Error("strict preparation failed for a non-stale reason"); report.strictDrift = await drift(); if (!report.strictDrift.length) throw Error("stale preparation had no verifiable drift"); report.diagnosticOverride = true; await save(); selectedEnv = { ...env, SEMIO_DEV_STALE_COMPONENT_POLICY: "serve" }; if ((await stage("prepare-pinned", dev, ["prepare", "draw", "react", "prototype"], selectedEnv)).code !== 0) throw Error("diagnostic prepare failed"); }
  if ((await stage("activate", dev, ["activate", "draw", "react", "prototype"], selectedEnv)).code !== 0) throw Error("activation failed");
  serve = Bun.spawn(["repo", ...tool, launcher, generated, `serve-${run}`, dev, "serve", "draw", "react", "prototype"], { cwd: root, env: selectedEnv, stdout: "inherit", stderr: "inherit" });
  return selectedEnv;
}
async function awaitServer(serveLog) {
  const deadline = Date.now() + 120000;
  for (;;) {
    if (serve && serve.exitCode !== null) throw Error(`serve exited ${serve.exitCode}`);
    let log = ""; try { log = await readFile(serveLog, "utf8"); } catch {}
    const announced = /serving draw for agent ([A-Za-z0-9._:-]{1,128}) at (http:\/\/(?:127\.0\.0\.1|0\.0\.0\.0):(\d+))/.exec(log);
    if (announced && announced[3] !== port) throw Error(`requested port ${port} but leased server announced ${announced[2]}`);
    if (announced) try { const r = await fetch(receiptUrl, { signal: AbortSignal.timeout(2000) }); if (r.ok) { const x = await r.json(); if (x.wasmSha256 !== pin) throw Error(`wrong served component ${x.wasmSha256}`); if (sourceCut) { const lease = verifyDrawCutServer(root, sourceCut, announced[1], announced[2]); cutServer = { owner: announced[1], origin: announced[2], pid: lease.pid, startedAtMs: lease.startedAtMs }; } break; } } catch (error) { if (String(error).includes("wrong served component") || String(error).includes("Draw source-cut serving lease differs")) throw error; }
    if (Date.now() >= deadline) throw Error(`leased server did not announce port ${port} in 120 seconds`);
    await new Promise(resolve => setTimeout(resolve, 1000));
  }
}
try {
  report.head = await verifyDrawHead(pin, sourceCut); await save();
  const model = report.head.model, receipt = JSON.parse(await readFile(join(moduleDir, "🧾️receipt.json"), "utf8"));
  if (receipt.wasmSha256 !== pin || receipt.semanticDescriptorSha256 !== report.head.semantic) throw Error("published module does not match the active Draw model");
  verifyCurrentSource("before preparation", model);
  if (sourceCut) await verifyDrawCutPublication(root, sourceCut, report.head);
  const selectedEnv = existingStrictLog === undefined ? await prepareOwnedServer() : env;
  await awaitServer(join(generated, existingStrictLog ?? `draw-native-serve-${run}.log`));
  const baseline = await checkpoint("before", model);
  if (process.env.IO28_ATTEST === "1") {
    const roles = (process.env.IO28_ATTEST_ROLES ?? "editor,viewer").split(",");
    if (roles.some(role => role !== "editor" && role !== "viewer")) throw Error("Expected Editor or Viewer attestation roles");
    for (const role of roles) {
      const result = await invoke([...tool, join(ticket, "attest-draw-journeys-26.ts"), `${run}-${role}`, pin, origin, role], sourceCut ? { ...selectedEnv, IO28_CUT_SERVER: JSON.stringify(cutServer) } : selectedEnv);
      let locales = [];
      if (result.code === 0) {
        const proof = JSON.parse(await readFile(join(generated, `attestation-${run}-${role}.json`), "utf8"));
        if (proof.status !== "passed" || proof.pinned !== pin || proof.origin !== origin || !Array.isArray(proof.journeys)) throw Error("Draw journey attestation differs");
        locales = proof.journeys.map(({ locale, result }) => ({ locale, result }));
      }
      report.journeys.push({ role, code: result.code, locales, detail: (result.out + result.err).slice(-2000) });
      await checkpoint(`${role}-after`, model, baseline);
    }
  }
  const modes = (process.env.IO28_MODES ?? "standalone,attached").split(",").filter(Boolean);
  if (!modes.length && !report.journeys.length) throw Error("Expected a Draw journey or IO probe");
  for (const mode of modes) {
    if (!["standalone", "attached"].includes(mode)) throw Error(`invalid probe mode ${mode}`);
    const output = join(generated, `${run}-${mode}`); if (join(output, "viewer-zoomed.png").length > 256) throw Error("probe output path exceeds 256 characters");
    const started = new Date().toISOString(), result = await invoke(["tools", "exec", "--light", "node", "--", join(ticket, "journey-io-viewer-28.mjs"), origin, "en", output], { ...selectedEnv, SEMIO_PROBE_GUEST_DIAGNOSTICS: process.env.SEMIO_PROBE_GUEST_DIAGNOSTICS ?? "1", IO28_ONLY: only, IO28_ATTACHED: mode === "attached" ? "1" : "0" });
    report.probes.push({ mode, started, completed: new Date().toISOString(), code: result.code, output, detail: (result.out + result.err).slice(-2000) }); await save();
    await checkpoint(`${mode}-after`, model, baseline);
  }
  report.acceptanceMatrixComplete = drawAcceptanceMatrixComplete(report.journeys);
  const successful = [...report.probes, ...report.journeys].every(probe => probe.code === 0);
  report.status = !successful ? "failed" : requireCurrentSource && !report.acceptanceMatrixComplete ? "partial" : "passed"; if (report.status !== "passed") process.exitCode = 1;
} catch (error) { report.status = "failed"; report.error = error.stack ?? String(error); process.exitCode = 1; }
finally { stop(); if (serve) await serve.exited; await save(); process.off("SIGINT", stop); process.off("SIGTERM", stop); }
