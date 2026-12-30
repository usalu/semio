import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "../../📴️offline/🧪️tests/offline-cancel.json" with { type: "json" };
import hit from "./offline-quiet-pointer.json" with { type: "json" };

test("offline preparation offers Cancel and the paused notice can resume it", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = source.slice(source.indexOf("const LOCALE_KEY"), source.indexOf("const release =")).replace("import.meta.url", '"https://draw.example/boot.js"');
  const code = source.slice(source.indexOf("const keepTheRest ="), source.indexOf("/** 🚧️ A preview"));
  const { window } = new JSDOM("<html><body></body></html>");
  const requests: object[] = [];
  const worker = { postMessage: (message: object) => { requests.push({ ...message }); } };
  const serviceWorker = Object.assign(new window.EventTarget(), { controller: worker, startMessages() {} });
  const button = (label: string) => {
    const found = [...window.document.querySelectorAll("button")].find(node => !node.hidden && node.textContent === label);
    assert.ok(found, `Visible ${label} button`);
    return found;
  };
  const send = (data: object) => serviceWorker.dispatchEvent(new window.MessageEvent("message", { data }));
  try {
    new Script(controls + code + "\nkeepTheRest();").runInNewContext({
      navigator: { serviceWorker, languages: ["en"] }, URL, window, document: window.document,
      getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setInterval: () => 1, clearInterval() {}, SITE: { text: { en: {}, de: {} } },
    });
    send({ type: "semio.rest-started" });
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, fixture.labels.progress);
    const checkPointer = (label: string) => {
      const action = button(label), panel = action.closest<HTMLElement>('[role="region"]')!;
      const status = panel.querySelector<HTMLElement>('[role="status"]')!;
      assert.equal(window.getComputedStyle(panel).pointerEvents, hit.panel);
      assert.equal(window.getComputedStyle(action).pointerEvents, hit.action);
      assert.equal(window.getComputedStyle(status).pointerEvents, hit.status);
    };
    checkPointer(fixture.labels.cancel);
    button(fixture.labels.cancel).click();
    assert.deepEqual(requests, [fixture.messages.start, fixture.messages.cancel]);
    send(fixture.messages.paused);
    assert.equal(window.document.querySelector('[role="status"]')?.textContent, fixture.labels.paused);
    assert.equal(window.document.documentElement.dataset.semioOffline, undefined);
    checkPointer(fixture.labels.resume);
    button(fixture.labels.resume).click();
    assert.deepEqual(requests, [fixture.messages.start, fixture.messages.cancel, fixture.messages.resume]);
  } finally { window.close(); }
});
