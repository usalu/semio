import assert from "node:assert/strict";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { test } from "node:test";
import { assessCoverage, auditInventory, verbRoster } from "./acceptance-coverage.mjs";
import { CONNECTED_AGENT_TEXT, CONNECTED_TEXT, connectedPdfVerdicts } from "./connected-pdf-evidence.mjs";

test("the five connected rows require the same real-product witnesses", async () => {
  const core = "semio_hub_stdio_pdf_1_7_editors_component.core.wasm";
  const secondCore = "semio_hub_stdio_pdf_1_7_editors_component.core2.wasm";
  const product = { [core]: "a".repeat(64), [secondCore]: "b".repeat(64) };
  const receipt = name => ({ url: `http://localhost/${name}`, status: 200, browserStatus: 200, fulfilled: true, hash: product[name] });
  const delivery = () => ({ verified: true, redirected: false, errors: [], served: { [core]: [receipt(core)], [secondCore]: [receipt(secondCore)] } });
  const marker = { actor: "b", x: 20, y: 30, width: 10, height: 10 };
  const phase = (head, value) => ({ head, digest: value.repeat(64), peerDigests: [value.repeat(64), value.repeat(64)], peers: [true, true] });
  const report = {
    schema: "semio.pdf.connected-acceptance/v1", product, productStable: true, pass: true, history: { pass: true }, closed: true, peerCleanup: true, localActor: "peer:a",
    catalogGeneration: "b".repeat(64), artifact: { kind: "s.stdio.pdf", space: "private", document: "pdf" },
    joined: [{ peers: ["peer:a", "peer:b"] }, { peers: ["peer:b", "peer:a"] }],
    served: [delivery(), delivery()],
    paths: ["/private/pdf", "/private/pdf"], remoteText: CONNECTED_TEXT,
    pointer: { appeared: true, cleared: true, marker }, caret: { appeared: true, cleared: true, marker },
    agent: {
      pass: true, channel: "shell", peerChannel: "shell", principals: ["agent:a", "agent:b"], audience: "agent", status: "SUCCEEDED", capabilityId: "stdio-pdf.s.stdio.pdf@1.7/*#editor.cmd.insert-text",
      baseline: { artifactId: "pdf", headEditId: "one" }, before: { headEditId: "one" }, after: { artifactId: "pdf", headEditId: "two" }, initialDigest: "1".repeat(64),
      initial: phase("one", "1"), inserted: phase("two", "2"), undone: phase("one", "3"), redone: phase("three", "4"),
      undo: { members: 1, warnings: [] }, redo: { members: 1, warnings: [] },
      saved: { ...phase("three", "4"), pass: true, format: "artifact:native", sha256: "5".repeat(64) },
    },
    export: {
      pass: true, audience: "chrome", action: "saveArtifactFile", declaration: "exportMediaFile",
      inPalette: true, outputPort: "artifact:native", markers: [CONNECTED_TEXT, CONNECTED_AGENT_TEXT], sha256: "c".repeat(64),
    },
  };
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const connected = features.filter(feature => ["presence-pointer", "presence-pointer-leave", "presence-caret", "presence-caret-clear", "exportMediaFile"].includes(feature.id));
  assert.equal(connected.length, 5);
  const palette = ["en", "de"].map(locale => ({ suite: "document", step: `${locale}: the export command downloads the edited PDF`, pass: true }));
  const isCovered = (value, verified = true, agentVerified = true, commandVerdicts = palette) => assessCoverage(connected, [...connectedPdfVerdicts(value, product, verified, agentVerified), ...commandVerdicts]).map(row => row.pass);
  assert.deepEqual(isCovered(report, true, true, palette.slice(0, 1)), [false, true, true, true, true]);
  assert.deepEqual(isCovered(report), [true, true, true, true, true]);
  assert.deepEqual(isCovered({ ...report, pointer: { ...report.pointer, cleared: false } }), [true, true, false, true, true]);
  assert.deepEqual(isCovered(report, false), [false, true, true, true, true]);
  assert.deepEqual(isCovered({ ...report, peerCleanup: false }), [false, false, false, false, false]);
  assert.deepEqual(isCovered({ ...report, served: [report.served[0], []] }), [false, false, false, false, false]);
  for (const broken of [{ ...report, pass: false }, { ...report, history: { pass: false } }, { ...report, agent: undefined }, { ...report, agent: { ...report.agent, undone: undefined } }, { ...report, agent: { ...report.agent, redone: { ...report.agent.redone, peers: [true, false] } } }, { ...report, agent: { ...report.agent, saved: { ...report.agent.saved, digest: "6".repeat(64) } } }]) assert.deepEqual(isCovered(broken), [false, false, false, false, false]);
  assert.deepEqual(isCovered(report, true, false), [false, false, false, false, false]);
  for (const agent of [{ ...report.agent, principals: ["agent:a", "agent:a"] }, { ...report.agent, inserted: { ...report.agent.inserted, peerDigests: ["2".repeat(64), "3".repeat(64)] } }, { ...report.agent, saved: { ...report.agent.saved, peerDigests: undefined } }]) assert.deepEqual(isCovered({ ...report, agent }), [false, false, false, false, false]);
  for (const broken of [
    { ...delivery(), served: { [core]: [receipt(core)] } },
    { ...delivery(), served: { ...delivery().served, [core]: [receipt(core), { ...receipt(core), hash: "f".repeat(64) }] } },
    { ...delivery(), served: { ...delivery().served, [core]: [{ ...receipt(core), fulfilled: false }] } },
    { ...delivery(), redirected: true },
    { ...delivery(), errors: ["worker setup failed"] },
    { ...delivery(), verified: false },
  ]) assert.deepEqual(isCovered({ ...report, served: [delivery(), broken] }), [false, false, false, false, false]);
  assert.throws(() => connectedPdfVerdicts(report, { ...product, [core]: "d".repeat(64) }, true));
});

test("each required verdict needs a passing match", () => {
  const feature = { id: "f", feature: "Feature", steps: ["^suite: apply$", "^suite: reopen$"] };
  const result = assessCoverage([feature], [
    { suite: "suite", step: "apply", pass: true },
    { suite: "suite", step: "apply", pass: false },
  ])[0];
  assert.equal(result.pass, false);
  assert.deepEqual(result.missing, ["^suite: reopen$"]);
  assert.deepEqual(result.failing, ["suite: apply"]);
  assert.equal(assessCoverage([feature], [{ suite: "suite", step: "apply", pass: true }, { suite: "suite", step: "reopen", pass: true }])[0].pass, true);
});

test("coverage gaps remain open even when every mapped verdict passes", () => {
  const [unproven, excluded] = assessCoverage([
    { id: "edit", feature: "Edit", steps: ["^ui: apply$"], gap: "Reopen not asserted" },
    { id: "hostEvent", feature: "Host event", steps: [], excluded: "Host plumbing" },
  ], [{ suite: "ui", step: "apply", pass: true }]);
  assert.equal(unproven.pass, false);
  assert.equal(unproven.status, "unproven");
  assert.equal(excluded.pass, true);
  assert.equal(excluded.status, "excluded");
});

test("historical snapshot command verdicts cannot prove the current Details and Source controls", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const ids = ["insertSnapshotValue", "removeSnapshotValue", "moveSnapshotValue", "renameSnapshotKey", "replaceSnapshotSource"];
  const rows = ids.map(id => features.find(feature => feature.id === id));
  assert.ok(rows.every(Boolean));
  const historical = ids.map(id => ({ suite: "journey", step: `en: ${id} command dispatched`, pass: true }));
  assert.ok(assessCoverage(rows, historical).every(row => !row.pass));
  const current = [...new Set(rows.flatMap(row => row.steps))].map(pattern => {
    const [suite, ...step] = pattern.slice(1, -1).split(": ");
    return { suite, step: step.join(": "), pass: true };
  });
  assert.ok(assessCoverage(rows, current).every(row => row.status === "unproven"));
  const withoutGaps = rows.map(({ gap, ...row }) => row);
  assert.ok(assessCoverage(withoutGaps, current).every(row => row.pass));
  for (const verdict of current) {
    const pattern = "^" + verdict.suite + ": " + verdict.step + "$";
    const result = assessCoverage(withoutGaps, current.filter(item => item !== verdict));
    assert.ok(result.filter(row => rows.find(feature => feature.id === row.id).steps.includes(pattern)).every(row => !row.pass));
  }
});

test("an applicability exclusion requires every mapped assertion to pass", () => {
  const feature = { id: "selection", feature: "Use Selection", steps: ["^ui: numeric page key$"], excluded: "No selection reference" };
  const result = (verdicts) => assessCoverage([feature], verdicts)[0];
  assert.equal(result([]).status, "unproven");
  assert.equal(result([{ suite: "ui", step: "numeric page key", pass: false }]).status, "failed");
  assert.equal(result([{ suite: "ui", step: "numeric page key", pass: true }]).status, "excluded");
});

test("a newly exposed action or stale matrix row blocks inventory completeness", () => {
  const result = auditInventory(["a", "b"], [
    { id: "a", feature: "A", action: true, steps: ["a"] },
    { id: "a", feature: "Duplicate", action: true, steps: ["a"] },
    { id: "c", feature: "Stale", action: true, steps: ["c"] },
  ]);
  assert.deepEqual(result, { complete: false, missing: ["b"], stale: ["c"], duplicate: ["a"] });
});

test("the verb roster joins actions, commands, window-kind actions and mode commands so migrated verbs are neither missing nor stale", () => {
  const app = { actions: [{ id: "undo" }], commands: [{ id: "set-page" }, { id: "insert-image" }], windowKinds: [{ actions: [{ id: "zoom-in" }, { id: "undo" }] }], modes: [{ commands: [{ id: "mode-verb" }] }] };
  const roster = verbRoster(app);
  assert.deepEqual(roster, ["insert-image", "mode-verb", "set-page", "undo", "zoom-in"]);
  const row = id => ({ id, feature: id, action: true, steps: [] });
  assert.equal(auditInventory(roster, roster.map(row)).complete, true);
  assert.deepEqual(auditInventory(verbRoster({ ...app, commands: [] }), roster.map(row)).stale, ["insert-image", "set-page"]);
  assert.deepEqual(auditInventory(roster, roster.filter(id => id !== "set-page").map(row)).missing, ["set-page"]);
});

test("the acceptance matrix has valid selectors, unique IDs, and an explicit reason for each empty row", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  assert.equal(new Set(features.map(feature => feature.id)).size, features.length);
  for (const feature of features) {
    assert.ok(feature.steps.length > 0 || feature.gap || feature.excluded, feature.id);
    for (const pattern of feature.steps) assert.doesNotThrow(() => new RegExp(pattern, "u"), feature.id);
  }
});

test("large PDF acceptance requires predecessor closure in both locales", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const feature = features.find(item => item.id === "large");
  const verdicts = ["en", "de"].flatMap(locale => ["open the bachelor thesis", "thesis title edit saves incrementally", "the saved thesis reopens with the new title", "the predecessor completes its instance close"].map(step => ({ suite: "document", step: `${locale}: ${step}`, pass: true })));
  assert.equal(assessCoverage([feature], verdicts)[0].pass, true);
  for (const locale of ["en", "de"]) assert.equal(assessCoverage([feature], verdicts.filter(row => row.step !== `${locale}: the predecessor completes its instance close`))[0].pass, false);
});

test("protected PDF coverage requires authenticated retry and cancellation in each locale", async () => {
  const { features } = JSON.parse(await readFile(new URL("./acceptance-features.json", import.meta.url), "utf8"));
  const feature = features.find(item => item.id === "protected-pdf");
  const outcomes = ["refuses a wrong password and opens after retry", "cancels and preserves the current document"];
  const verdicts = ["en", "de"].flatMap(locale => ["encrypted-aes256", "encrypted-rc4"].flatMap(file =>
    outcomes.map(outcome => ({ suite: "protected", step: `${locale}: ${file} ${outcome}`, pass: true }))));
  assert.equal(assessCoverage([feature], verdicts)[0].pass, true);
  assert.equal(assessCoverage([feature], verdicts.slice(0, -1))[0].pass, false);
  assert.equal(assessCoverage([feature], verdicts.map(verdict => ({ ...verdict, suite: "document" })))[0].pass, false);
});

test("official host requires loopback URL, staging proof, instance and a single worker", async () => {
  const { officialHost } = await import("./acceptance-host.mjs");
  assert.equal(officialHost({}), undefined);
  const env = { PDF_OFFICIAL_URL: "http://127.0.0.1:4123/", PDF_ACCEPTANCE_STAGED_PROOF: "/proof.json", PDF_OFFICIAL_INSTANCE: "/instance", PDF_OFFICIAL_CUT_MODULE: "/cut/module", PDF_OFFICIAL_SOURCE_ROOT: "/source" };
  assert.deepEqual(officialHost(env), { url: env.PDF_OFFICIAL_URL, proof: env.PDF_ACCEPTANCE_STAGED_PROOF, instance: env.PDF_OFFICIAL_INSTANCE, jobs: 1, cut: { module: env.PDF_OFFICIAL_CUT_MODULE, sourceRoot: env.PDF_OFFICIAL_SOURCE_ROOT } });
  assert.throws(() => officialHost({ ...env, PDF_OFFICIAL_CUT_MODULE: "", PDF_OFFICIAL_SOURCE_ROOT: "" }));
  assert.throws(() => officialHost({ ...env, PDF_OFFICIAL_CUT_MODULE: "" }));
  assert.throws(() => officialHost({ ...env, PDF_OFFICIAL_SOURCE_ROOT: "" }));
  assert.throws(() => officialHost({ ...env, PDF_OFFICIAL_INSTANCE: "" }));
  assert.throws(() => officialHost({ ...env, PDF_ACCEPTANCE_STAGED_PROOF: "" }));
  assert.throws(() => officialHost({ ...env, PDF_ACCEPTANCE_JOBS: "2" }));
  assert.throws(() => officialHost({ ...env, PDF_OFFICIAL_URL: "https://example.com/" }));
});

test("official delivery proof requires one successful receipt per locale", async () => {
  const { officialReceiptsComplete } = await import("./acceptance-host.mjs");
  const row = (locale, pass = true) => ({ suite: "journey", step: "the official browser received fresh PDF 1.7 editor WASM", pass, evidence: { locale } });
  assert.equal(officialReceiptsComplete([row("en-US"), row("de-DE")]), true);
  assert.equal(officialReceiptsComplete([row("en-US")]), false);
  assert.equal(officialReceiptsComplete([row("en-US"), row("en-US")]), false);
  assert.equal(officialReceiptsComplete([row("en-US"), row("de-DE", false)]), false);
});

test("official readiness retries a transient HTTP failure and reports a bounded failure", async context => {
  const { waitForOfficialHost } = await import("./acceptance-host.mjs");
  const vectors = JSON.parse(await readFile(new URL("./acceptance-host-cases.json", import.meta.url), "utf8"));
  for (const { statuses, ready } of vectors) {
    let attempts = 0;
    const server = createServer((_, response) => {
      response.writeHead(statuses[Math.min(attempts++, statuses.length - 1)]).end("fixture");
    });
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    context.after(() => {
      server.close();
      server.closeAllConnections();
    });
    const address = `http://127.0.0.1:${server.address().port}/`;
    const probe = waitForOfficialHost(address, new AbortController().signal, ready ? 5000 : 1250);
    if (ready) {
      await probe;
      assert.equal(attempts, statuses.length);
    } else {
      await assert.rejects(probe, /Official PDF host.*HTTP 503/);
      assert.ok(attempts >= 1);
    }
  }
});

test("official readiness cancellation closes a pending HTTP probe", async context => {
  const { waitForOfficialHost } = await import("./acceptance-host.mjs");
  const server = createServer();
  server.listen(0, "127.0.0.1");
  await once(server, "listening");
  context.after(() => {
    server.close();
    server.closeAllConnections();
  });
  const controller = new AbortController();
  const reason = new Error("fixture cancelled readiness");
  const request = once(server, "request", { signal: AbortSignal.timeout(5000) });
  const probe = waitForOfficialHost(`http://127.0.0.1:${server.address().port}/`, controller.signal);
  await request;
  controller.abort(reason);
  await assert.rejects(probe, error => error === reason);
});
