import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import Ajv from "ajv";
import { browserMatrixProblems, coldEditorProblems, proofOfConceptProblems, proofOfConceptUrl, releaseJourneys, releaseJourneyShard, releaseProblems, siteFingerprint } from "./📦️site-evidence.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";

const names = ["first-visit", "persistence-reload"];
const artifact = "9".repeat(64);
const revision = releaseBrowserRevision();
const report = (name, overrides = {}) => ({ name, at: "2026-12-24T10:00:00.000Z", artifact, revision, url: "http://127.0.0.1:6081/", passed: 1, failed: 0, faults: [], ...overrides });

test("site identity includes order-independent paths and asset bytes", () => {
  const index = ["index.html", Buffer.from("index")];
  const worker = ["worker.js", Buffer.from("worker")];
  assert.equal(siteFingerprint([index, worker]), siteFingerprint([worker, index]));
  assert.notEqual(siteFingerprint([index, worker]), siteFingerprint([index, ["worker.js", Buffer.from("changed")]]));
  assert.notEqual(siteFingerprint([index, worker]), siteFingerprint([index, ["other.js", worker[1]]]));
});

test("release journeys require the browser sources that the publisher expects", () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️release-browser-revision.json", import.meta.url), "utf8"));
  const matches = new Ajv().compile({ type: "object", properties: { revision: { const: fixture.expectedRevision } }, required: ["revision"] });
  for (const { name, revision, accepted } of fixture.cases) {
    const observed = report(names[0], { revision });
    assert.equal(matches(observed), accepted, name);
    assert.equal(releaseProblems(artifact, [names[0]], [observed], fixture.expectedRevision).length === 0, accepted, name);
  }
});

test("publish requires passing results for each expected journey on the current artifact", () => {
  assert.deepEqual(releaseProblems(artifact, names, names.map(name => report(name))), []);
  assert.deepEqual(releaseProblems(artifact, names, [report(names[0])]), ["missing current result: persistence-reload"]);
  for (const overrides of [{ artifact: "old" }, { url: "https://example.test:6081/" }]) {
    assert.deepEqual(releaseProblems(artifact, names, [report(names[0]), report(names[1], overrides)]), ["missing current result: persistence-reload"]);
  }
  for (const overrides of [{ failed: 1 }, { passed: 0 }, { faults: ["page crashed"] }]) {
    assert.deepEqual(releaseProblems(artifact, names, [report(names[0]), report(names[1], overrides)]), ["journey failed: persistence-reload"]);
  }
});

test("release staging refuses a descriptor without the native cross-check", () => {
  const stage = fileURLToPath(new URL("./🐍️stage-note-component.ts", import.meta.url));
  const capture = fileURLToPath(new URL("./🗑️generated/stage-guard-missing-capture.json", import.meta.url));
  const flags = process.versions.bun ? [] : ["--experimental-transform-types"];
  const result = spawnSync(process.execPath, [...flags, stage, "release", "--capture", capture], {
    env: { ...process.env, SEMIO_DESCRIPTOR_SOURCE: "module" },
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(result.status, 1);
  assert.match(result.stderr, /Release staging requires the native descriptor emitter/);
});

test("the newest required journey determines release eligibility", () => {
  const prior = report(names[0], { at: "2026-12-24T10:00:00.000Z", failed: 1 });
  const corrected = report(names[0], { at: "2026-12-24T10:05:00.000Z" });
  const laterFailure = report(names[0], { at: "2026-12-24T10:06:00.000Z", failed: 1 });
  const other = report(names[1], { at: "2026-12-24T10:01:00.000Z" });
  assert.deepEqual(releaseProblems(artifact, names, [corrected, other, prior]), []);
  assert.deepEqual(releaseProblems(artifact, names, [laterFailure, corrected, other, prior]), ["journey failed: first-visit"]);
  assert.deepEqual(releaseProblems(artifact, names, [corrected, other, { ...prior, at: corrected.at }]), ["journey failed: first-visit"]);
});

test("production requires the same release on all three engines with every persistence check", () => {
  const checks = [
    "the edit reaches the device",
    "the text is there after a reload",
    "the whole document is identical after a reload",
    "a new tab opens the same document",
  ].map(name => ({ name, passed: true }));
  const rows = ["chromium", "firefox", "webkit"].map(engine => ({
    engine, url: "http://127.0.0.1:6081/", identity: { profile: "release", artifact }, revision, startup: "editor", faults: [], checks,
  }));
  assert.deepEqual(browserMatrixProblems(artifact, rows), []);
  const prototype = rows.map(row => ({ ...row, url: proofOfConceptUrl, identity: { profile: "prototype", artifact } }));
  assert.deepEqual(proofOfConceptProblems(artifact, prototype), []);
  assert.equal(proofOfConceptProblems(artifact, rows).length, 3);
  assert.equal(proofOfConceptProblems("stale", prototype).length, 3);
  assert.equal(browserMatrixProblems(artifact, prototype).length, 3);
  assert.deepEqual(browserMatrixProblems(artifact, rows.slice(0, 2)), ["missing or failed browser matrix: webkit"]);
  for (const overrides of [
    { revision: undefined },
    { revision: "previous" },
    { url: "http://127.0.0.1:6082/" },
    { identity: { profile: "prototype", artifact } },
    { identity: { profile: "release", artifact: "stale" } },
    { startup: "notice" },
    { faults: ["runtime error"] },
    { checks: [...checks.slice(0, -1), checks[0]] },
    { checks: [...checks.slice(0, -1), { ...checks.at(-1), passed: false }] },
  ]) assert.deepEqual(browserMatrixProblems(artifact, [rows[0], { ...rows[1], ...overrides }, rows[2]]), ["missing or failed browser matrix: firefox"]);
});

test("release shards are nonempty, disjoint, and cover every required journey", () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️release-sharding.json", import.meta.url), "utf8"));
  const synthetic = Array.from({ length: fixture.length }, (_, index) => index);
  for (const [shard, expected] of fixture.cases) {
    if (expected === null) assert.throws(() => releaseJourneyShard(shard, synthetic));
    else assert.deepEqual(releaseJourneyShard(shard, synthetic), expected);
  }
  for (const count of [2, 3, 5]) {
    const groups = Array.from({ length: count }, (_, index) => releaseJourneyShard(`${index + 1}/${count}`));
    assert.deepEqual(groups.flat().sort(), [...releaseJourneys].sort());
  }
});

test("publication requires measured cold editor transfer for the current release", () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️cold-editor-evidence.json", import.meta.url), "utf8"));
  for (const [label, overrides, expected] of fixture.cases) {
    const actual = overrides === null ? null : { ...fixture.base, revision, ...overrides };
    assert.equal(coldEditorProblems(fixture.artifact, actual).length === 0, expected, label);
  }
});

test("release transpilation preserves an explicitly configured tool failure", () => {
  const stage = new URL("./🐍️stage-note-component.ts", import.meta.url).href;
  const missing = fileURLToPath(new URL("./🗑️generated/missing-transpile-tool", import.meta.url));
  const code = `const {nativeTranspile} = await import(${JSON.stringify(stage)}); nativeTranspile("release");`;
  const flags = process.versions.bun ? [] : ["--experimental-transform-types"];
  const result = spawnSync(process.execPath, [...flags, "--input-type=module", "--eval", code], {
    env: { ...process.env, SEMIO_NATIVE_TRANSPILE_BIN: missing },
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /missing-transpile-tool/);
});

test("staging accepts only captures from the requested Cargo profile", async () => {
  const { requireProfile } = await import("./🐍️stage-note-component.ts");
  const fixture = JSON.parse(readFileSync(new URL("./🧫️release-capture-profile.json", import.meta.url), "utf8"));
  for (const [label, args, profile, expected] of fixture.cases) {
    if (expected) assert.doesNotThrow(() => requireProfile(args, profile), label);
    else assert.throws(() => requireProfile(args, profile), label);
  }
});

test("capture provenance resolves Cargo homes on POSIX and Windows", async () => {
  const { cargoRegistryHome } = await import("./🐍️stage-note-component.ts");
  const fixture = JSON.parse(readFileSync(new URL("./🧫️release-capture-profile.json", import.meta.url), "utf8"));
  for (const [manifest, expected] of fixture.registryHomes) assert.equal(cargoRegistryHome(manifest) ?? null, expected, manifest);
});
