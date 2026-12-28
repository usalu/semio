/** 🧪 Checks first-visit offline warming with a DOM that resolves boot independently of service worker registration. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { JSDOM } from "jsdom";

const program = readFileSync(new URL("../start/warm.js", import.meta.url), "utf8");
const descriptor = "/plugin/descriptor/🔣️.json";
const core = "/plugin/core.wasm.gz.bin";
const runtime = program.replace("const runtime = [];", `const runtime = ${JSON.stringify([descriptor, core])};`);

function start(loading) {
  const { window } = new JSDOM(`<!doctype html><body>${loading ? '<div id="semio-boot"></div>' : ''}</body>`, {
    url: "https://gis.semio-tech.com/map/",
    runScripts: "outside-only",
  });
  const messages = [];
  Object.defineProperty(window.performance, "getEntriesByType", { value: () => [] });
  Object.defineProperty(window.navigator, "serviceWorker", {
    value: {
      register: async () => {},
      ready: Promise.resolve({ active: { postMessage: ({ loaded }) => messages.push(Array.from(loaded)) } }),
    },
  });
  window.eval(runtime);
  return { window, messages };
}

const settle = () => new Promise((resolve) => setImmediate(resolve));

test("warms the descriptor while booting and the engine after boot, once", async () => {
  const { window, messages } = start(true);
  try {
    await settle();
    assert.equal(messages.length, 1);
    assert.ok(messages[0].includes(descriptor));
    assert.ok(!messages[0].includes(core));
    window.document.body.append(window.document.createElement("main"));
    await settle();
    assert.equal(messages.length, 1);
    window.document.getElementById("semio-boot").remove();
    await settle();
    assert.equal(messages.length, 2);
    assert.ok(messages[1].includes(core));
    window.document.body.append(window.document.createElement("footer"));
    await settle();
    assert.equal(messages.length, 2);
  } finally {
    window.close();
  }
});

test("warms the engine when service worker registration finishes after boot", async () => {
  const { window, messages } = start(false);
  try {
    await settle();
    assert.equal(messages.filter((paths) => paths.includes(core)).length, 1);
  } finally {
    window.close();
  }
});
