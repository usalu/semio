import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";
import { test } from "node:test";
import { jobEnvironment, plan } from "./static-acceptance-plan.mjs";
const cases = JSON.parse(await readFile(new URL("./static-acceptance-cases.json", import.meta.url)));
for (const [index, item] of cases.entries()) test(`plan fixture ${index}`, () => {
  if (item.error) assert.throws(() => plan(item.args));
  else assert.deepEqual(plan(item.args).jobs.map(job => job.name), item.jobs);
  if (item.detail) assert.deepEqual(plan(item.args).jobs, item.detail);
});

test("the exact static site seal is a runner option and cannot reach any journey environment", () => {
  const args = ["--site", "candidate", "--run", "verified", "--gates", "save"];
  const selected = plan([...args, "--site-seal", "/release.json"]);
  assert.equal(selected.siteSeal, "/release.json");
  assert.deepEqual(selected.jobs, plan(args).jobs);
  assert.throws(() => plan([...args, "--site-seal", "/release.json", "--site-seal", "/other.json"]));
});

test("repeat receives the same static origin and only its admitted overrides", async () => {
  const { jobEnvironment } = await import("./static-acceptance-plan.mjs");
  const { jobs: [job] } = plan(["--site", "candidate", "--run", "verified", "--gates", "repeat", "--core-proof", "/exact.json"]);
  const inherited = {
    PATH: "/bin",
    PDF_ACCEPTANCE_PYTHON: "/oracle",
    PDF_FIREFOX_BINARY: "/firefox",
    PDF_JOURNEY_MEMORY_LIMIT: "bypass",
    PDF_STATIC_CORE_PROOF: "/old.json",
    SEMIO_RUNTIME_DIAGNOSTICS: "1",
    INSERT_WAIT_MS: "1"
  };
  assert.deepEqual(jobEnvironment(job, inherited, "http://127.0.0.1:99/", "verified/repeat-1200k", "/fixtures"), {
    PATH: "/bin",
    PDF_ACCEPTANCE_PYTHON: "/oracle",
    PDF_STATIC_CORE_PROOF: "/exact.json",
    PDF_PANE_URL: "http://127.0.0.1:99/",
    PDF_JOURNEY_OUT: "verified/repeat-1200k"
  });
  const { jobs: [firefox] } = plan(["--site", "candidate", "--run", "verified", "--gates", "firefox"]);
  assert.equal(jobEnvironment(firefox, inherited, "http://127.0.0.1:99/", "verified/firefox", "/fixtures").PDF_FIREFOX_BINARY, "/firefox");
});


test("optional extraction has separate locales and no inherited PDF overrides", async () => {
  const { jobEnvironment } = await import("./static-acceptance-plan.mjs");
  const { jobs } = plan(["--site", "candidate", "--run", "extract", "--gates", "extraction"]);
  assert.deepEqual(jobs, ["en", "de"].map(locale => ({ name: "extraction-" + locale, script: "sweep-image-extraction.ts", args: [locale], env: {} })));
  for (const job of jobs) assert.deepEqual(jobEnvironment(job, { PATH: "/bin", PDF_ACCEPTANCE_PYTHON: "/oracle", PDF_PANE_URL: "https://bad", PDF_JOURNEY_OUT: "old", PDF_STEP_DEADLINE_MS: "1", SEMIO_RUNTIME_DIAGNOSTICS: "1" }, "http://127.0.0.1:99/", "extract/" + job.name, "/fixtures"), {
    PATH: "/bin", PDF_ACCEPTANCE_PYTHON: "/oracle", PDF_PANE_URL: "http://127.0.0.1:99/", PDF_JOURNEY_OUT: "extract/" + job.name, PDF_JOURNEY_FIXTURES: "/fixtures"
  });
  assert.ok(!plan(["--site", "candidate", "--run", "default"]).jobs.some(job => job.script === "sweep-image-extraction.ts"));
});


test("optional attachment and organization jobs bind locales and clear overrides", async () => {
  const { jobEnvironment } = await import("./static-acceptance-plan.mjs");
  const { jobs } = plan(["--site", "candidate", "--run", "optional", "--gates", "attachments,page-organization"]);
  assert.deepEqual(jobs, ["attachments", "page-organization"].flatMap(gate => ["en", "de"].map(locale => ({ name: gate + "-" + locale, script: gate === "attachments" ? "sweep-attachments-draft.ts" : "sweep-page-organization-draft.ts", args: [locale], env: {} }))));
  for (const job of jobs) assert.deepEqual(jobEnvironment(job, { PATH: "/bin", PDF_ACCEPTANCE_PYTHON: "/oracle", PDF_PANE_URL: "https://bad", PDF_JOURNEY_OUT: "old", PDF_STEP_DEADLINE_MS: "1", SEMIO_RUNTIME_DIAGNOSTICS: "1" }, "http://127.0.0.1:99/", "optional/" + job.name, "/fixtures"), {
    PATH: "/bin", PDF_ACCEPTANCE_PYTHON: "/oracle", PDF_PANE_URL: "http://127.0.0.1:99/", PDF_JOURNEY_OUT: "optional/" + job.name, PDF_JOURNEY_FIXTURES: "/fixtures"
  });
  assert.ok(!plan(["--site", "candidate", "--run", "default"]).jobs.some(job => /sweep-(attachments|page-organization)-draft/.test(job.script)));
});


test("merge history is an explicit locale-bound job requirement", () => {
  const args=["--site","candidate","--run","verified","--gates","merge-pages"];
  assert.deepEqual(plan(args).jobs.map(job=>job.env),[{},{}]);
  assert.deepEqual(plan([...args,"--merge-history"]).jobs.map(job=>job.env),[{PDF_MERGE_HISTORY:"1"},{PDF_MERGE_HISTORY:"1"}]);
  assert.throws(()=>plan(["--site","candidate","--run","verified","--gates","save","--merge-history"]));
  assert.throws(()=>plan([...args,"--merge-history","--merge-history"]));
});

test("sealed previews exercise page navigation in each language", () => {
  const { jobs } = plan(["--site", "candidate", "--run", "page-navigation", "--gates", "previews"]);
  assert.deepEqual(jobs.map(job => job.args.filter(arg => arg.startsWith("navigation-"))), [["navigation-en"], ["navigation-de"]]);
});

test("selected attachment evidence uses only the sealed static origin and explicit cohort", () => {
  const job = { script: "selected-attachment-journey.ts", env: { PDF_SELECTED_ATTACHMENT_MODE: "small" } };
  const inherited = {
    PATH: "/bin",
    PDF_ACCEPTANCE_PYTHON: "/oracle",
    PDF_CONNECTED_HUB_URL: "https://unrelated.invalid/",
    PDF_SELECTED_ATTACHMENT_MODE: "full",
    PDF_PANE_URL: "https://unrelated.invalid/",
    PDF_JOURNEY_OUT: "old",
    PDF_JOURNEY_FIXTURES: "old-fixtures",
  };
  assert.deepEqual(jobEnvironment(job, inherited, "http://127.0.0.1:99/", "sealed/browser", "/isolated-fixtures"), {
    PATH: "/bin",
    PDF_ACCEPTANCE_PYTHON: "/oracle",
    PDF_SELECTED_ATTACHMENT_MODE: "small",
    PDF_PANE_URL: "http://127.0.0.1:99/",
    PDF_JOURNEY_OUT: "sealed/browser",
    PDF_JOURNEY_FIXTURES: "/isolated-fixtures",
  });
});
