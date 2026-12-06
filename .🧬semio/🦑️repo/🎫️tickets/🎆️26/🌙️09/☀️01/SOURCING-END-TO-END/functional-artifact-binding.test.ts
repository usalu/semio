import { strict as assert } from "node:assert";
import { validateEvidence, validateVerdicts, validateLaunchEvidence } from "./functional-artifact-binding.ts";
const ids = ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"];
const url = "http://127.0.0.1:6081/";
const plugins = ids.map((pluginId, i) => ({ pluginId, artifactSha256: String(i).repeat(64) }));
const refresh = { action: "refresh", url, owner: "owner", pid: 123, changed: ["sourcing"] };
const browser = { url, activated: plugins, outcomes: [{ locale: "en-US", ready: true, panels: ["Pool", "Curated", "Preview", "Grid"] }, { locale: "de-DE", ready: true, panels: ["Pool", "Kuratiert", "Vorschau", "Raster"] }] };
const live = { url, owner: "owner", pid: 123, startedAtMs: 456, plugins };
const proof = validateEvidence(refresh, browser, live);
assert.deepEqual(validateEvidence(refresh, browser, live, proof), proof);
for (const [r, b, l, baseline] of [
  [{ ...refresh, action: "probe" }, browser, live, proof],
  [{ ...refresh, pid: 124 }, browser, live, proof],
  [{ ...refresh, changed: [] }, browser, live, proof],
  [refresh, { ...browser, url: "http://127.0.0.1:6082/" }, live, proof],
  [refresh, { ...browser, outcomes: browser.outcomes.slice(0, 1) }, live, proof],
  [refresh, { ...browser, activated: [...plugins, plugins[0]] }, live, proof],
  [refresh, browser, { ...live, plugins: plugins.map((p, i) => i ? p : { ...p, artifactSha256: "f".repeat(64) }) }, proof],
  [refresh, browser, { ...live, startedAtMs: 457 }, proof],
] as const) assert.throws(() => validateEvidence(r, b, l, baseline));
console.log("functional artifact binding fixtures passed");

const verdict = (step: string, pass = true, evidence: unknown = {}) => ({ step, pass, evidence });
validateVerdicts([verdict("en: open pool"), verdict("de: open pool"), verdict("en: another step")]);
for (const rows of [[], [verdict("en: open pool")], [verdict("de: open pool")], [verdict("en: "), verdict("de: open pool")], [verdict("en: open pool"), verdict("de: open pool", false)], [verdict("en: open pool"), verdict("de: open pool", true, null)], [verdict("en: open pool"), verdict("fr: open pool")], [verdict("en: open pool"), { step: "de: open pool", pass: "true", evidence: {} }]]) assert.throws(() => validateVerdicts(rows));

const launch = { action: "launch", url, owner: "owner", pid: 123, startedAtMs: 456, sourceContentSha256: "a".repeat(64) };
const prior = { ...proof, owner: "old", pid: 122, startedAtMs: 455, plugins: plugins.map((p, i) => i ? p : { ...p, artifactSha256: "b".repeat(64) }) };
const launchProof = validateLaunchEvidence(launch, browser, live, prior, "a".repeat(64));
assert.deepEqual(validateLaunchEvidence(launch, browser, live, prior, "a".repeat(64), launchProof), launchProof);
for (const [a, l, old, source] of [[{ ...launch, action: "refresh" }, live, prior, "a".repeat(64)], [{ ...launch, startedAtMs: 455 }, live, prior, "a".repeat(64)], [launch, live, proof, "a".repeat(64)],
  [launch, live, { ...prior, owner:"other", pid:live.pid }, "a".repeat(64)],
  [launch, live, { ...prior, startedAtMs:live.startedAtMs }, "a".repeat(64)], [launch, live, prior, "b".repeat(64)], [launch, live, { ...prior, plugins }, "a".repeat(64)] ] as const) assert.throws(() => validateLaunchEvidence(a, browser, l, old, source));
