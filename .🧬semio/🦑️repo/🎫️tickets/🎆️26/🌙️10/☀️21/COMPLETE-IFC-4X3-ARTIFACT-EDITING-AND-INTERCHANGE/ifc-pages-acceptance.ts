/** 🎭 Runs focused native IFC browser acceptance against the exact published Pages directory. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, readFile, rm } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { inspectIfcPagesCandidate } from "./ifc-pages-size.ts";

const [directory, mode] = process.argv.slice(2);
assert.ok(directory, "Pass the exact candidate directory");
assert.ok(mode === undefined || mode === "--poc", "Use --poc for the proof-of-concept smoke test");
const proofOfConcept = mode === "--poc";
const candidate = await inspectIfcPagesCandidate(directory);
console.log(JSON.stringify(candidate));
const generated = join(import.meta.dirname, "🗑️generated");
const timingFile = join(generated, "ifc-timings.json");
const exportFile = join(generated, "native-wall.ifc");
await mkdir(generated, { recursive: true });
await Promise.all([rm(timingFile, { force: true }), rm(exportFile, { force: true })]);
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
const { server, origin } = await serveStaticSite(candidate.root);
const control = new AbortController();
const cancel = () => control.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
try {
  const child = spawn("repo", [
    "tools", "exec", "--light", "playwright", "--", "test",
    "--config", "🏢️semio-tech/🎡️play/🔨️modules/🧪️e2e/🎚️config/🟦️.ts",
    "🎭️acceptance/🟦️.ts",
    "--grep", proofOfConcept ? "native IFC wall" : "native IFC (wall|edition)",
    "--output", join(generated, "pw"),
  ], {
    env: { ...process.env, PLAYWRIGHT_BASE_URL: origin, PLAY_E2E_IFC_ROUTE: "./", PLAY_E2E_IFC_TIMINGS: timingFile, PLAY_E2E_IFC_EXPORT: exportFile, PLAY_E2E_IFC_POC: proofOfConcept ? "1" : "0" },
    stdio: "inherit",
    signal: control.signal,
  });
  const [code] = await once(child, "close");
  assert.equal(code, 0, "IFC Pages browser acceptance failed");
  console.log(await readFile(timingFile, "utf8"));
} finally {
  process.off("SIGINT", cancel);
  process.off("SIGTERM", cancel);
  await closeStaticSite(server);
}
