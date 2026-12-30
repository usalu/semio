import { readFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
const worker = Bun.argv.find(value => value.startsWith("--worker="))?.slice("--worker=".length);
if (!worker || (worker !== "any" && !/^g[0-9]+-[a-z0-9]+$/.test(worker))) throw Error("Specify a fleet worker or any");
const browserOutput = Bun.argv.find(value => value.startsWith("--browser-wasm-output="))?.slice("--browser-wasm-output=".length);
const testFile = Bun.argv.find(value => value.startsWith("--test-file="))?.slice("--test-file=".length);
if (testFile === "" || testFile && browserOutput) throw Error("Specify one fleet test file or browser output");
const operation = browserOutput
  ? ["--on",worker,"--seconds=2400","cargo","build","--configuration=prototype","--target=wasm32-unknown-unknown","--packages=semio-renderer-wgpu-component","--worker-verify-lock",`--output=${browserOutput}`,"."]
  : testFile
    ? ["--on", worker, "--seconds=1200", "test-file", "--", testFile]
    : ["--on", worker, "--seconds=20", "doctor"];
if (Bun.argv.includes("--plan")) {
  const operationRoot = new URL("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/",import.meta.url);
  const { remoteRunArgumentsV1 } = await import(new URL("⌨️command/🟦️.ts",operationRoot).href);
  const { remoteOperationTableV1, resolveRemoteOperationV1 } = await import(new URL("📐️policy/🟦️.ts",operationRoot).href);
  const table = remoteOperationTableV1();
  const parsed = remoteRunArgumentsV1(["run", ...operation],table);
  const resolved = resolveRemoteOperationV1(table,parsed.id,parsed.arguments);
  if (!resolved.ok) throw Error(JSON.stringify(resolved));
  console.log(JSON.stringify(parsed));
  process.exit(0);
}
const watchSeconds = Number(Bun.argv.find(value => value.startsWith("--watch-seconds="))?.slice("--watch-seconds=".length) ?? 180);
if (!Number.isInteger(watchSeconds) || watchSeconds < 1 || watchSeconds > 1800) throw Error("Watch seconds must be an integer from 1 to 1800");
const deadline = performance.now() + watchSeconds * 1_000;
let nextSummary = 0;
let attemptedStamp = 0;
let lastCut: { origin: string; wallMs: number } | undefined;
while (performance.now() < deadline) {
  try {
    const cut = JSON.parse(await readFile(".cache/f/replica-cut.json", "utf8"));
    if (typeof cut.origin === "string" && Number.isSafeInteger(cut.wallMs)) lastCut = cut;
  } catch (error) {
    if (!(error instanceof SyntaxError) && (error as NodeJS.ErrnoException).code !== "ENOENT") throw error;
  }
  const age = lastCut ? Date.now() - lastCut.wallMs : undefined;
  if (performance.now() >= nextSummary) {
    console.log("Cut origin", lastCut?.origin ?? "unavailable", "age in milliseconds", age ?? "unavailable");
    nextSummary = performance.now() + 30_000;
  }
  if (lastCut && age !== undefined && age >= 0 && age <= 15_000 && lastCut.wallMs > attemptedStamp) {
    attemptedStamp = lastCut.wallMs;
    const run = Bun.spawn(["repo","fleet","run","--language=en",...operation], {
      stdout:"inherit",stderr:"inherit",env:{...process.env,SEMIO_FLEET_RUN_FALLBACK:"off"},
    });
    const timeout = browserOutput || testFile ? undefined : setTimeout(()=>run.kill("SIGINT"), 45_000);
    const code = await run.exited;
    if (timeout) clearTimeout(timeout);
    console.log(browserOutput ? "Browser Wasm build exit" : testFile ? "Fleet test exit" : "Doctor exit", code, "cut wall timestamp", attemptedStamp);
    process.exitCode = code;
    if (testFile && code === 2) continue;
    break;
  }
  await delay(700);
}
if (!attemptedStamp) {
  console.error("No locally settled cut entered the admission freshness window");
  process.exitCode = 2;
}
