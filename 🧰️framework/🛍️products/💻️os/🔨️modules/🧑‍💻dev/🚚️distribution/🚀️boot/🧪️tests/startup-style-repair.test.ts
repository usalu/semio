import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { setImmediate } from "node:timers/promises";
import { test } from "node:test";
import { Script } from "node:vm";
import { JSDOM, VirtualConsole } from "jsdom";
import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import fixture from "./startup-style-repair.json" with { type: "json" };

for (const row of fixture.scenarios) test(`failed startup style retries safely on ${row.name}`, async () => {
  const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
  const source = script.slice(script.indexOf("/** 🎨️ Attaches startup styles"), script.indexOf("const prepareUpdate ="));
  const { window } = new JSDOM(`<head><link rel="stylesheet" data-semio-startup-style="${fixture.href}" integrity="${fixture.integrity}" crossorigin="anonymous"></head>`);
  const style = () => window.document.querySelector('link[rel="stylesheet"]')!;
  let current = true;
  try {
    const apply = new Script(source + "\napplyStartupStyles;").runInNewContext({ window, setTimeout, clearTimeout });
    const starting = apply(new URL(fixture.entry), () => current) as Promise<void>;
    const original = style();
    original.dispatchEvent(new window.Event("error"));
    await starting;
    await setImmediate();
    const immediateRetry = style();
    assert.notEqual(immediateRetry, original);
    assert.equal(immediateRetry.getAttribute("href"), fixture.href);
    assert.equal(immediateRetry.getAttribute("integrity"), fixture.integrity);
    assert.equal(immediateRetry.getAttribute("crossorigin"), "anonymous");
    immediateRetry.dispatchEvent(new window.Event("error"));
    await setImmediate();
    assert.equal(style(), immediateRetry, "A second failure must not spin the network");
    current = !row.retired;
    window.dispatchEvent(new window.Event("online"));
    const onRecovery = style();
    if (row.retired) assert.equal(onRecovery, immediateRetry);
    else {
      assert.notEqual(onRecovery, immediateRetry);
      assert.equal(onRecovery.getAttribute("href"), fixture.href);
      onRecovery.dispatchEvent(new window.Event("load"));
      window.dispatchEvent(new window.Event("online"));
      assert.equal(style(), onRecovery);
    }
    assert.equal(window.document.querySelectorAll('link[rel="stylesheet"]').length, 1);
  } finally { window.close(); }
});

test("a real stylesheet retry paints after a transient origin refusal", { timeout: 5000 }, async () => {
  let requests = 0;
  const server = createServer((_request, response) => {
    if (++requests === 1) response.writeHead(503).end();
    else response.writeHead(200, { "content-type": "text/css" }).end(fixture.stylesheet);
  });
  const ready = once(server, "listening");
  server.listen(0, "127.0.0.1");
  await ready;
  try {
    const script = await readFile(new URL("../🟨️.js", import.meta.url), "utf8");
    const source = script.slice(script.indexOf("/** 🎨️ Attaches startup styles"), script.indexOf("const prepareUpdate ="));
    const base = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
    const { window } = new JSDOM(`<head><link rel="stylesheet" data-semio-startup-style="${fixture.href}"></head><main></main>`,
      { url: base, resources: "usable", virtualConsole: new VirtualConsole() });
    try {
      const apply = new Script(source + "\napplyStartupStyles;").runInNewContext({ window, setTimeout, clearTimeout });
      await apply(new URL("assets/app.js", base), () => true);
      const color = () => window.getComputedStyle(window.document.querySelector("main")!).color;
      for (let attempt = 0; attempt < 75 && color() !== fixture.expectedColor; attempt++) {
        await new Promise(resolve => setTimeout(resolve, 10));
      }
      assert.equal(color(), fixture.expectedColor);
      assert.equal(requests, 2);
    } finally { window.close(); }
  } finally {
    server.closeAllConnections();
    await new Promise<void>(resolve => server.close(() => resolve()));
  }
});
