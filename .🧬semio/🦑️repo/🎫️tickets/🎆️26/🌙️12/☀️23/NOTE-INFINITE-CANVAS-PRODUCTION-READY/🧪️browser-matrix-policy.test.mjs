import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import Ajv from "ajv";
import { EventEmitter } from "node:events";
import { test } from "node:test";
import { documentMatches, matrixStatusProblems, requestFailureIsFault, trackBrowserOrigin, trackMatrixPage } from "./📦️browser-matrix-policy.mjs";

const fixture = JSON.parse(readFileSync(new URL("./🧫️browser-matrix-policy.json", import.meta.url), "utf8"));

test("only known navigation cancellation fallbacks are ignored", () => {
  for (const [failure, expected] of fixture.requests) assert.equal(requestFailureIsFault(failure), expected, failure);
});

test("matrix collects browser faults while preserving known cancelled navigations", () => {
  const page = new EventEmitter();
  page.url = () => "http://127.0.0.1:6082/";
  const faults = [];
  trackMatrixPage(page, faults);
  page.emit("requestfailed", { url: page.url, failure: () => ({ errorText: "net::ERR_ABORTED" }) });
  assert.deepEqual(faults, []);
  page.emit("pageerror", new Error("fault"));
  page.emit("crash");
  page.emit("console", { type: () => "error", text: () => "bad" });
  page.emit("requestfailed", { url: page.url, failure: () => ({ errorText: "connection refused" }) });
  page.emit("response", { url: page.url, status: () => 500 });
  assert.deepEqual(faults.map((fault) => fault.split(":")[0]), ["pageerror", "crash", "console", "requestfailed", "http"]);
});

test("new tab must contain the entire persisted document", () => {
  for (const [expected, actual, pass] of fixture.documents) assert.equal(documentMatches(expected, actual), pass);
});

test("prototype and release matrices require the exact identity and all engines", () => {
  const checks = ["the edit reaches the device", "the text is there after a reload", "the whole document is identical after a reload", "a new tab opens the same document"].map(name => ({ name, passed: true }));
  const identity = { profile: "prototype", artifact: "9".repeat(64) };
  const url = "http://127.0.0.1:6082/";
  const rows = ["chromium", "firefox", "webkit"].map(engine => ({ engine, url, identity, startup: "editor", faults: [], checks }));
  assert.deepEqual(matrixStatusProblems(url, identity, rows), []);
  assert.notEqual(matrixStatusProblems(url, null, rows).length, 0);
  assert.notEqual(matrixStatusProblems(url, identity, [{ ...rows[0], startup: "notice" }, ...rows.slice(1)]).length, 0);
  assert.notEqual(matrixStatusProblems(url, identity, [{ ...rows[0], faults: ["console: error"] }, ...rows.slice(1)]).length, 0);
  assert.notEqual(matrixStatusProblems("http://127.0.0.1:6081/", identity, rows).length, 0);
});

test("browser-context traffic includes requests created by service workers", () => {
  const origin = "http://127.0.0.1:6081/";
  const vectors = fixture.networkOrigins;
  const validate = new Ajv().compile({ type: "array", items: { type: "array", minItems: 2, maxItems: 2, items: [{ type: "string" }, { type: "boolean" }] } });
  assert.equal(validate(vectors), true);
  const context = new EventEmitter();
  const faults = [];
  trackBrowserOrigin(context, origin, (...fault) => faults.push(fault));
  for (const [url] of vectors) context.emit("request", { url: () => url, serviceWorker: () => ({}) });
  assert.deepEqual(faults, vectors.filter(([, external]) => external).map(([url]) => ["external-request", url]));
});
