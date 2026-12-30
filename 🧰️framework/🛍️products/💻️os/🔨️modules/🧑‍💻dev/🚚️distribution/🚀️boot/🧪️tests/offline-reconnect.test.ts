import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "../../📴️offline/🧪️tests/offline-reconnect.json" with { type: "json" };

test("the launcher identifies a restored connection when requesting offline preparation", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const code = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  const requests: object[] = [];
  const worker = { postMessage: (message: object) => { requests.push({ ...message }); } };
  const serviceWorker = { controller: worker, addEventListener() {}, startMessages() {} };
  try {
    new Script(code + "\nkeepTheRest();").runInNewContext({ navigator: { serviceWorker }, window, document: window.document, show() {}, view: null });
    assert.deepEqual(requests, [{ type: "semio.rest" }]);
    window.dispatchEvent(new window.Event("online"));
    assert.deepEqual(requests, [{ type: "semio.rest" }, fixture.message]);
  } finally { window.close(); }
});
