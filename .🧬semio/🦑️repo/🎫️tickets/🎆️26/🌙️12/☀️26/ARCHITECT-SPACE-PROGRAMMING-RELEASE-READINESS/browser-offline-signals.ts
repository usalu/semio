import assert from "node:assert/strict";
import { OfflineResourceFailuresV1 } from "./offline-browser-failures.ts";
import { launchAcceptanceBrowserV1 } from "./playwright-engine.ts";

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  fetch: request => new URL(request.url).pathname === "/"
    ? new Response('<!doctype html><meta charset="utf-8"><link rel="icon" href="data:,">', { headers: { "content-type": "text/html" } })
    : new Response("ready", { headers: { "cache-control": "no-store" } }),
});
try {
  const browser = await launchAcceptanceBrowserV1();
  try {
    const engine = browser.browserType().name();
    const gate = new OfflineResourceFailuresV1(engine, server.url.origin);
    const context = await browser.newContext();
    const page = await context.newPage();
    const consoleErrors: { text: string; url: string }[] = [];
    page.on("console", event => {
      if (event.type() === "error") consoleErrors.push({ text: event.text(), url: event.location().url });
    });
    await page.goto(server.url.href);
    const reach = () => page.evaluate(() => fetch("/probe", { cache: "no-store" }).then(response => response.text()));
    assert.equal(await reach(), "ready");
    await context.setOffline(true);
    const request = page.waitForEvent("requestfailed", { predicate: event => new URL(event.url()).pathname === "/probe", timeout: 5000 });
    const error = await page.evaluate(async () => {
      try {
        await fetch("/probe", { cache: "no-store" });
      } catch (failure) {
        return String(failure);
      }
    });
    const refused = await request;
    const failure = refused.failure()?.errorText;
    assert.ok(error && failure);
    assert.ok(gate.record("request", refused.url(), failure));
    await context.setOffline(false);
    assert.equal(await reach(), "ready");
    assert.equal(consoleErrors.length, 1);
    for (const { url, text } of consoleErrors) assert.ok(gate.record("console", url, text));
    assert.deepEqual(gate.finish(), []);
    console.log(JSON.stringify({ engine, error, failure, consoleErrors }));
  } finally {
    await browser.close();
  }
} finally {
  await server.stop(true);
}
