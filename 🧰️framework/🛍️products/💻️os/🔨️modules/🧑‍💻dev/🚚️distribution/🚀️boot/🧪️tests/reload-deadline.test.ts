import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM } from "jsdom";
import fixture from "./reload-deadline.json" with { type: "json" };

test("page reload times out safely and retries using a new save check", async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const source = script.slice(script.indexOf("const prepareUpdate ="), script.indexOf("const boot ="));
  type Notice = { text: string; busy?: boolean; action?: { label: string; run: () => void } };
  const notices: Notice[] = [], checks: ReturnType<typeof Promise.withResolvers<void>>[] = [];
  const timers = new Map<number, { run: () => void; delay: number }>();
  const window = new EventTarget();
  let next = 0, reloads = 0;
  window.addEventListener("semio:before-update", raw => {
    const event = raw as CustomEvent<{ waitUntil: (work: Promise<void>) => void }>;
    const check = Promise.withResolvers<void>();
    checks.push(check);
    event.detail.waitUntil(check.promise);
  });
  const reload = new Script(source + "\nreloadWhenSaved;").runInNewContext({
    window, CustomEvent,
    location: { reload() { reloads++; } },
    show: (notice: Notice) => notices.push(notice),
    setTimeout: (run: () => void, delay: number) => { timers.set(++next, { run, delay }); return next; },
    clearTimeout: (id: number) => timers.delete(id),
  });

  for (let request = 0; request < fixture.requests; request++) reload();
  assert.equal(checks.length, 1);
  assert.equal(notices.at(-1)?.text, fixture.busy);
  assert.equal(notices.at(-1)?.busy, true);
  assert.equal(reloads, 0);
  assert.equal(timers.size, 1);
  const deadline = [...timers.values()][0]!;
  assert.equal(deadline.delay, fixture.deadline);
  deadline.run();
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(notices.at(-1)?.text, fixture.timedOut);
  const retry = notices.at(-1)!.action!;
  assert.equal(retry.label, fixture.retry);
  assert.equal(timers.size, 0);

  retry.run();
  retry.run();
  assert.equal(checks.length, 2);
  checks[0]!.resolve();
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(reloads, 0);
  checks[1]!.resolve();
  await new Promise(resolve => setImmediate(resolve));
  assert.equal(reloads, 1);
  assert.equal(timers.size, 0);
});

for (const row of fixture.languages) test(`save-gated reload preserves keyboard focus in ${row.locale}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const controls = script.slice(script.indexOf("const LOCALE_KEY"), script.indexOf("const release ="))
    .replace("import.meta.url", '"https://draw.example/semio-boot.js"');
  const reload = script.slice(script.indexOf("const prepareUpdate ="), script.indexOf("const boot ="));
  const { window } = new JSDOM("<main></main>", { url: "https://draw.example/" });
  const held = Promise.withResolvers<void>();
  let preparations = 0, deadline = () => {};
  window.addEventListener("semio:before-update", raw => {
    preparations++;
    (raw as CustomEvent<{ waitUntil: (work: Promise<void>) => void }>).detail.waitUntil(held.promise);
  });
  try {
    new Script(controls + reload + '\nshow({ text: "stale", action: { label: "reload", run: reloadWhenSaved } });').runInNewContext({
      SITE: { text: { en: {}, de: {} } }, URL, window, document: window.document, CustomEvent: window.CustomEvent,
      navigator: { languages: [row.locale] }, localStorage: window.localStorage,
      getComputedStyle: window.getComputedStyle.bind(window), matchMedia: () => ({ matches: false }),
      setInterval: () => 1, setTimeout: (callback: () => void) => { deadline = callback; return 1; }, clearTimeout() {},
    });
    const button = [...window.document.querySelectorAll("button")].find(node => node.textContent === row.reload)!;
    assert.ok(button);
    button.focus();
    button.click();
    assert.equal(window.document.activeElement, button);
    assert.equal(button.hidden, false);
    assert.equal(button.getAttribute("aria-disabled"), "true");
    assert.equal(window.document.querySelector("progress")?.getAttribute("aria-label"), row.saving);
    button.click();
    assert.equal(preparations, 1);
    deadline();
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(button.getAttribute("aria-disabled"), "false");
    assert.equal(window.document.activeElement, button);
    assert.equal(window.document.querySelector('[role="alert"]')?.textContent, row.timedOut);
  } finally { held.resolve(); window.close(); }
});
