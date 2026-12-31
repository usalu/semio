/** 🧪️ Uses an authored startup trace to verify browser-independent request ordering. */
import assert from "node:assert/strict";
import test from "node:test";
import { EventEmitter } from "node:events";
import { JSDOM } from "jsdom";
import { assertPausedBeforeParts, assertStartupRequestOrder, observeCadStartup, startupRequestPaths } from "./cad-startup-request-order.mjs";

const part = name => ({ path: "/r/pinned/semio-parts/" + name + ".gzpart" });
const coreA = part("a"), coreB = part("b"), optional = part("lazy");
const entry = "/r/pinned/assets/cad.js";
const extension = "/r/pinned/🧩️extension-modules/extension.js";
const manifest = {
  files: [
    { load: "startup", parts: [coreA, coreB] },
    { load: "on-demand", parts: [coreA, optional] },
  ],
  entries: [entry],
};
const paths = startupRequestPaths(manifest, "http://localhost/cad");
const boundaries = { timeOrigin: 100, renderer: 130, scene: 180 };
const request = (path, at) => ({ path: new URL(path, "http://localhost").pathname, at });
const preload = request(entry, 105);
const required = [request(coreB.path, 111), request(coreA.path, 112)];
const cold = [preload, ...required, request(extension, 146), request(optional.path, 155)];

test("early entry preload can overlap startup parts and extensions can overlap first scene", () => {
  const result = assertStartupRequestOrder(paths, cold, boundaries);
  assert.deepEqual(result.startupPartPaths, [coreB.path, coreA.path]);
  assert.equal(result.rendererEntryRequestMs, 5);
  assert.equal(result.rendererActivationMs, 30);
  assert.equal(result.firstExtensionRequestMs, 46);
  assert.equal(result.extensionRequestsThroughScene, 2);
});

test("rejects optional requests before renderer activation, even after entry preload", () => {
  assert.throws(() => assertStartupRequestOrder(paths, [...cold, request(optional.path, 120)], boundaries), /on-demand.*before renderer activation/iu);
});

test("rejects missing and duplicate startup requests through first scene", () => {
  assert.throws(() => assertStartupRequestOrder(paths, cold.filter(row => row.path !== coreA.path), boundaries), /exactly once/iu);
  assert.throws(() => assertStartupRequestOrder(paths, [...cold, request(coreA.path, 170)], boundaries), /exactly once/iu);
  assert.throws(() => assertStartupRequestOrder(paths, [preload, request(coreA.path, 151), required[0]], boundaries), /before renderer activation/iu);
});

test("warm startup can load extensions without refetching startup parts", () => {
  assert.equal(assertStartupRequestOrder(paths, [preload, request(optional.path, 155)], boundaries, true).extensionRequestsThroughScene, 1);
  assert.throws(() => assertStartupRequestOrder(paths, [preload, request(coreA.path, 151)], boundaries, true), /warm startup/iu);
});

test("retains a real renderer activation and same-origin release entry witness", () => {
  assert.throws(() => assertStartupRequestOrder(paths, required, boundaries), /renderer entry/iu);
  assert.throws(() => assertStartupRequestOrder(paths, cold, { ...boundaries, renderer: null }), /renderer activation/iu);
});

test("pause ignores a renderer preload but rejects any requested core part", () => {
  assert.doesNotThrow(() => assertPausedBeforeParts([preload]));
  assert.throws(() => assertPausedBeforeParts([preload, request(optional.path, 115)]), /before any core request/iu);
});

test("observes the real loader DOM transition and keeps worker part timing", async () => {
  const pageUrl = "http://localhost/cad";
  const { window } = new JSDOM("<!doctype html><body><div id='semio-loader'><progress></progress></div><div id='cad-play-shape'><div data-instances-json='[]'></div></div>", { runScripts: "outside-only", url: pageUrl });
  try {
    window.performance.setResourceTimingBufferSize = () => {};
    window.PerformanceObserver = { supportedEntryTypes: [] };
    const context = new EventEmitter();
    const page = { context: () => context, addInitScript: fn => window.eval("(" + fn + ")()") };
    const capture = await observeCadStartup(page, pageUrl);
    const observations = window.cadStartupMeasurements;
    const bar = window.document.querySelector("progress");
    bar.value = 0;
    const pause = window.document.createElement("button");
    bar.parentElement.append(pause);
    pause.remove();
    assert.equal(observations.renderer, null);
    const when = window.performance.timeOrigin;
    const emit = (path, startTime, responseEnd, serviceWorker) => context.emit("request", {
      url: () => new URL(path, pageUrl).href,
      timing: () => ({ startTime, responseEnd }),
      serviceWorker: () => serviceWorker,
    });
    emit(coreA.path, when + 1, 1, null);
    emit(optional.path, when + 3, 10, {});
    emit("http://different.invalid" + coreB.path, when + 2, 1, null);
    assert.deepEqual(capture.requests(), [
      { path: coreA.path, at: when + 1, finishedAt: when + 2 },
      { path: optional.path, at: when + 3, finishedAt: when + 13 },
    ]);
    bar.removeAttribute("value");
    assert.ok(observations.renderer >= when);
    window.document.querySelector("[data-instances-json]").setAttribute("data-instances-json", "[{}]");
    await Promise.resolve();
    assert.ok(observations.scene >= observations.renderer);
    capture.reset();
    assert.deepEqual(capture.requests(), []);
  } finally {
    window.close();
  }
});
