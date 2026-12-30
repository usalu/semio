import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./progress-announcement.json" with { type: "json" };

test("download progress updates remain available without repeating the live notice", async () => {
  const source = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = source.slice(source.indexOf("const LOCALE_KEY"), source.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  const { document } = window;
  try {
    const show = new Script(controls + "\nshow;").runInNewContext({
      SITE: { text: { en: { loading: fixture.notice }, de: {} } },
      URL, document, navigator: { languages: ["en-US"] }, localStorage: window.localStorage,
      getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setInterval: () => 1,
    });
    const [first, ...later] = fixture.progress;
    show({ text: "loading", total: fixture.total, done: first });
    const status = document.querySelector('[role="status"]')!;
    const bar = document.querySelector("progress")!;
    const emitted = new window.MutationObserver(() => undefined);
    emitted.observe(status, { attributes: true, childList: true, characterData: true, subtree: true });
    for (const done of later) show({ text: "loading", total: fixture.total, done });
    assert.equal(emitted.takeRecords().length, 0);
    assert.equal(status.textContent, fixture.notice);
    assert.equal(bar.value, fixture.progress.at(-1));
    assert.equal(bar.getAttribute("aria-valuetext"), fixture.spoken);
    show({ text: "cancelled" });
    assert.ok(emitted.takeRecords().length);
    assert.equal(status.textContent, fixture.finished);
    assert.equal(bar.hasAttribute("aria-valuetext"), false);
    emitted.disconnect();
  } finally { window.close(); }
});
