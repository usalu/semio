/** 📴️ Verifies an online edit, then offline fresh navigation, edit and reload. */
import { blocks, insert, mod, persisted, plain, ready, settled, spot, until } from "./🐍️journey-lib.mjs";

export async function offlineFreshNavigation(page, { check, context, open }) {
  const before = await persisted(page);
  await insert(page, "text", await spot(page, 0.4, 0.4));
  await page.keyboard.type("Online before staging"); await page.keyboard.press(`${mod}+Enter`); await settled(page);
  check("first edit works online", (await blocks(page)).some(block => plain(block).includes("Online before staging")));
  const saved = await persisted(page, before.digest);
  check("online edit reached local storage", saved.records > 0 && saved.digest !== before.digest);
  await page.waitForFunction(() => navigator.serviceWorker.controller?.scriptURL.endsWith("/offline-worker.js"), undefined, { timeout: 120000 });
  const worker = await page.evaluate(async () => { const registration = await navigator.serviceWorker.ready; const names = (await caches.keys()).filter(name => name.startsWith("semio-static-v1-")); return { script: registration.active?.scriptURL, caches: names, count: names.length === 1 ? (await (await caches.open(names[0])).keys()).length : 0 }; });
  check("worker staged in background", worker.script?.endsWith("/offline-worker.js") && worker.caches.length === 1 && worker.count > 0, worker);
  await context.setOffline(true);
  const offline = await open({ boot: false });
  await ready(offline, 30000);
  check("offline fresh navigation opens saved edit", (await blocks(offline)).some(block => plain(block).includes("Online before staging")));
  const offlineBefore = await persisted(offline);
  await insert(offline, "text", await spot(offline, 0.6, 0.6));
  await offline.keyboard.type("Offline edit"); await offline.keyboard.press(`${mod}+Enter`); await settled(offline);
  check("offline edit is visible", (await blocks(offline)).some(block => plain(block).includes("Offline edit")));
  const offlineSaved = await persisted(offline, offlineBefore.digest);
  check("offline edit reached local storage", offlineSaved.records > 0 && offlineSaved.digest !== offlineBefore.digest);
  await offline.reload({ waitUntil: "domcontentloaded" }); await ready(offline, 30000);
  check("offline reload keeps the edit", (await until(offline, all => all.some(block => plain(block).includes("Offline edit")))).some(block => plain(block).includes("Offline edit")));
}
