import { chromium, webkit } from "playwright";
import { mkdtempSync, rmSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";
import { ready, url } from "./🐍️journey-lib.mjs";
import { isNoteCoreUrl, shell } from "./🐍️journeys-shell.mjs";

const engine = process.env.SEMIO_CACHE_BROWSER === "webkit" ? webkit : chromium;

test("the built site downloads its Note cores once across reload and browser restart", { timeout: 160_000 }, async () => {
  const profile = mkdtempSync(fileURLToPath(new URL("./🗑️generated/reload-", import.meta.url)));
  let context;
  try {
    context = await engine.launchPersistentContext(profile, { locale: "en-US" });
    const page = context.pages()[0] ?? await context.newPage();
    await shell["warm-core-reload"].run(page, {
      context,
      check: (label, passed, details) => assert.ok(passed, label + " " + JSON.stringify(details)),
    });
    await context.close();
    context = await engine.launchPersistentContext(profile, { locale: "en-US" });
    let restartedRequests = 0;
    context.on("request", request => { if (isNoteCoreUrl(request.url())) restartedRequests += 1; });
    const reopened = context.pages()[0] ?? await context.newPage();
    await reopened.goto(url, { waitUntil: "domcontentloaded" });
    await ready(reopened, 30000);
    assert.equal(restartedRequests, 0, "a restarted profile reuses all persisted Note cores");
  } finally {
    await context?.close();
    rmSync(profile, { recursive: true, force: true });
  }
});
