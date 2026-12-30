import assert from "node:assert/strict";

/** 🧊 Uses a fresh Playwright context with service workers blocked for a direct online observation. */
export async function createSmokePageV1(browser, directCold) {
  if (!directCold) return browser.newPage({ locale: "en-US" });
  const context = await browser.newContext({ locale: "en-US", serviceWorkers: "block" });
  return context.newPage();
}

/** 🏷️ Describes the actual browser controls without asserting offline readiness or disabled HTTP cache. */
export function directColdScopeV1() {
  return { mode: "direct online, fresh browser context", serviceWorkers: "blocked", httpCache: "fresh browser context; default HTTP cache policy", offlineReadiness: "not tested" };
}

/** 🔍️ Records controller state before refusing an unavailable API or a controlled page. */
export async function observeNoControllerV1(page, stage, observations, elapsedMs) {
  const state = await page.evaluate(() => ({
    supported: "serviceWorker" in navigator,
    controller: "serviceWorker" in navigator ? navigator.serviceWorker.controller?.scriptURL ?? null : null,
  }));
  observations.push({ stage, elapsedMs, ...state });
  assert.equal(state.supported, true, "Service worker API must be observable");
  assert.equal(state.controller, null, "Direct-cold page must have no service worker controller");
}
