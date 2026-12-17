import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { createHash } from "node:crypto";
import { strict as assert } from "node:assert";
import { nativeCandidateProof } from "./native-candidate-artifact.ts";

/** 🧭️ Runs each native-candidate journey under its own 768 MB grant and validates its actual bilingual verdict. */
const root = import.meta.dir;
const origin = process.env.SOURCING_URL;
if (origin !== "http://127.0.0.1:6082/") throw new Error("Set SOURCING_URL to the confirmed native candidate http://127.0.0.1:6082/");
const frontendRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const frontendPaths = [
  "🗣️Interpreter/🎛️control-port/container.tsx",
  "🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts",
  "🏛️ShellHost/🔎️command-bar/🟦️.tsx",
  "🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx",
  "🏛️ShellHost/🔎️command-bar/🔸️command/🟦️.tsx",
  "🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx",
  "🏛️ShellHost/⌨️window-scope/🟦️.ts",
];

/** 🧬️ Records the exact renderer source bytes served by the active Vite process next to native proof. */
async function frontendProof() {
  return await Promise.all(frontendPaths.map(async path => {
    const file = resolve(frontendRoot, path);
    const response = await fetch(new URL(`/@fs${file.split("/").map(encodeURIComponent).join("/")}?raw&import`, origin), { signal: AbortSignal.timeout(15_000) });
    assert.ok(response.ok && response.headers.get("content-type")?.includes("javascript"), `Vite did not serve ${path}`);
    const served = await response.text();
    const source = await readFile(file, "utf8");
    assert.ok(served.startsWith("export default "), `Vite source wrapper changed for ${path}`);
    const module = await import(`data:text/javascript;base64,${Buffer.from(served).toString("base64")}`);
    assert.equal(module.default, source, `Vite source differs from workspace ${path}`);
    return { path, sha256: createHash("sha256").update(source).digest("hex") };
  }));
}

const output = join(root, "🗑️generated", `native-journeys-${Date.now()}`);
await mkdir(output, { recursive: false });
const proof = await nativeCandidateProof(origin);
const frontend = await frontendProof();
await writeFile(join(output, "frontend.json"), `${JSON.stringify(frontend, null, 2)}\n`, { flag: "wx" });
await writeFile(join(output, "artifact.json"), JSON.stringify(proof, null, 2) + "\n", { flag: "wx" });
const suites = [
  { name: "role-close-focused", script: "role-close-focused.ts" },
  { name: "editing", script: "journey-editing.ts" },
  { name: "history", script: "journey-history.ts" },
  { name: "operations", script: "journey-operations.ts" },
  { name: "collaboration", script: "journey-collaboration.ts" },
  { name: "journey", script: "sourcing-journey.ts" },
  { name: "surfaces", script: "journey-surfaces.ts" },
] as const;
const requested = process.argv.slice(2);
assert.ok(requested.every(name => suites.some(suite => suite.name === name)), "Unknown native journey suite");
const selected = requested.length ? suites.filter(suite => requested.includes(suite.name)) : suites;
const clean = { ...process.env };
for (const key of ["SEMIO_HOST_CAPACITY_GRANT", "SEMIO_HOST_CAPACITY_PLAN", "SEMIO_HOST_CAPACITY_HANDOVER", "STEPS", "SOURCING_HUB_ONLY", "SOURCING_HUB_SERVE_URL", "SOURCING_RELAY_CONTROL"]) delete clean[key];
const results: { suite: string; run: number; validation: number }[] = [];
async function repo(args: string[], env: Record<string, string | undefined>) {
  const child = Bun.spawn(["repo", ...args], { env, stdout: "inherit", stderr: "inherit", stdin: "ignore" });
  return await child.exited;
}
for (const suite of selected) {
  const directory = join(output, suite.name);
  const archive = suite.name === "operations" ? { HANDOFF_EXTRA: "128", HANDOFF_GATE: "admission", HANDOFF_FAST_CANCEL: "1" } : {};
  const env = { ...clean, ...archive, SOURCING_URL: origin, JOURNEY_ARTIFACTS: directory, JOURNEY: suite.name };
  const run = await repo(["capacity", "run", "--memory=768", "--cpu=1", "--", "repo", "tools", "exec", "--light", "bun", "--", join(root, suite.script)], env);
  const verdict = join(directory, `${suite.name}.json`);
  let validation = 1;
  if (suite.name === "role-close-focused") {
    try {
      const rows = JSON.parse(await readFile(verdict, "utf8"));
      const expected = ["en", "de"].map(language => `${language}: four Viewer and Editor role round trips close without original owner faults`);
      validation = Array.isArray(rows) && rows.length === 2 && rows.every((row, i) => row.step === expected[i] && row.pass === true && row.evidence?.trips === 4 && Array.isArray(row.evidence.closeFaults) && row.evidence.closeFaults.length === 0) ? 0 : 1;
    } catch { validation = 1; }
  } else {
    validation = await repo(["tools", "exec", "--light", "bun", "--", join(root, "functional-artifact-binding.ts"), "verdicts", verdict, suite.name], env);
  }
  assert.deepEqual(await nativeCandidateProof(origin), proof, `Activation changed during ${suite.name}`);
  assert.deepEqual(await frontendProof(), frontend, `Renderer source changed during ${suite.name}`);
  results.push({ suite: suite.name, run, validation });
  await writeFile(join(output, "summary.json"), `${JSON.stringify({ origin, results }, null, 2)}\n`);
  console.log(`${suite.name}: run=${run} validation=${validation}`);
}
console.log(`Evidence: ${output}`);
process.exitCode = results.every(row => row.run === 0 && row.validation === 0) ? 0 : 1;
