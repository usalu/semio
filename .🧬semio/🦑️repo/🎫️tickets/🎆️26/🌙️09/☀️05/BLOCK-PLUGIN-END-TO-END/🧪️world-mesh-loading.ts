import assert from "node:assert/strict";
import { countBy, sumBy, uniqBy } from "lodash-es";
import { chromium } from "playwright";
import { resolve } from "node:path";
import cases from "./🔣️world-mesh-loading.json";
import progressLaws from "./🔣️world-mesh-progress.json";

const { worldMeshDownloadProgress } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/📏️progress/🟦️.ts"));
const samples = new Map([
 ["left", progressLaws.known], ["right", progressLaws.known], ["stone", progressLaws.other],
 ["corrupt", { key: "bad", read: 12, total: 1 }],
 ["overflow", { key: "large", read: 0, total: Number.MAX_SAFE_INTEGER }],
]);
for (const law of progressLaws.cases) {
 const unique = uniqBy(law.sources.map(source => samples.get(source)), sample => sample?.key);
 const total = sumBy(unique, sample => sample?.total ?? 0);
 const valid = unique.every(sample => sample && sample.read >= 0 && sample.read <= sample.total);
 const reference = valid && total > 0 && Number.isSafeInteger(total) ? { read: sumBy(unique, sample => sample?.read ?? 0), total } : null;
 assert.deepEqual(reference, law.expected);
 assert.deepEqual(worldMeshDownloadProgress(law.sources, source => {
  const reading = samples.get(source);
  return reading && [reading];
 }) ?? null, law.expected);
}

const { createWorldMeshLoading } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/⏳️mesh-loading/🟦️.ts"));
const stores = { first: createWorldMeshLoading(), second: createWorldMeshLoading() };
const owners = new Map<string, () => void>();
const oracle = new Map<string, { world: string; url: string; outcome: string }>();
let notifications = 0;
const stop = Object.values(stores).map(store => store.subscribe(() => notifications++));
let expectedNotifications = 0;
let previous = "0,0,0,0,0,0";
const outcomes = ["pending", "failed", "cancelled"] as const;
for (const law of cases) {
 if (law.step === "enter" && (law.world === "first" || law.world === "second") && law.url) {
  const outcome = law.outcome === "failed" || law.outcome === "cancelled" ? law.outcome : "pending";
  owners.set(law.owner, stores[law.world].enter(law.url, outcome));
  oracle.set(law.owner, { world: law.world, url: law.url, outcome });
 } else {
  owners.get(law.owner)?.();
  oracle.delete(law.owner);
 }
 const independent = outcomes.flatMap(outcome => ["first", "second"].map(world =>
  Object.keys(countBy([...oracle.values()].filter(owner => owner.world === world && owner.outcome === outcome), "url")).length));
 const expected = [...law.counts, ...(law.failed ?? [0, 0]), ...(law.cancelled ?? [0, 0])];
 assert.deepEqual(independent, expected);
 assert.deepEqual(outcomes.flatMap(outcome => Object.values(stores).map(store => store.getSnapshot()[outcome])), expected);
 if (independent.join(",") !== previous) expectedNotifications++;
 previous = independent.join(",");
 assert.equal(notifications, expectedNotifications);
}
for (const unsubscribe of stop) unsubscribe();

const build = await Bun.build({
 entrypoints: ["./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🧪️world-mesh-loading-fixture.tsx"],
 target: "browser", format: "esm", define: { "process.env.NODE_ENV": JSON.stringify("production") },
 external: ["pdfjs-dist/build/pdf.worker.min.mjs?url"],
});
assert.ok(build.success, build.logs.join("\n"));
const module = await build.outputs[0]!.text();
const browser = await chromium.launch({ channel: "chrome" });
try {
 const page = await browser.newPage();
 page.on("pageerror", error => { throw error; });
 await page.route("http://127.0.0.1:19747/**", route => new URL(route.request().url()).pathname === "/world.js"
  ? route.fulfill({ contentType: "text/javascript", body: module })
  : route.fulfill({ contentType: "text/html", body: '<!doctype html><main></main><script type="module" src="/world.js"></script>' }));
 await page.goto("http://127.0.0.1:19747/");
 const first = page.locator("#first"), second = page.locator("#second");
 const firstProgress = first.getByRole("progressbar", { name: "Loading meshes" });
 const secondProgress = second.getByRole("progressbar", { name: "Netze werden geladen" });
 await firstProgress.waitFor();
 await secondProgress.waitFor();
 const count = (id: string, value: string) => page.waitForFunction(({ id, value }) =>
  document.querySelector("#" + id + " [data-pending-meshes]")?.getAttribute("data-pending-meshes") === value, { id, value });
 await count("first", "1");
 await count("second", "2");
 const reportBytes = (key: string, read: number, total: number) => page.evaluate(({ key, read, total }) =>
  (window as Window & { reportMeshBytes: (key: string, read: number, total: number) => void }).reportMeshBytes(key, read, total),
 { key, read, total });
 assert.equal(await firstProgress.getAttribute("value"), null);
 await reportBytes("forest", progressLaws.known.read, progressLaws.known.total);
 await page.waitForFunction(() => document.querySelector("#first progress")?.getAttribute("value") === "128");
 assert.equal(await firstProgress.getAttribute("max"), "512");
 assert.equal(await secondProgress.getAttribute("value"), null);
 await reportBytes("stone", progressLaws.other.read, progressLaws.other.total);
 await page.waitForFunction(() => document.querySelector("#second progress")?.getAttribute("value") === "136");
 assert.equal(await secondProgress.getAttribute("max"), "544");
 const forestConsumers = () => page.evaluate(() => (window as Window & { activeForestConsumers: () => number }).activeForestConsumers());
 assert.equal(await forestConsumers(), 4);
 await first.getByRole("button", { name: "Cancel mesh loading" }).click();
 await firstProgress.waitFor({ state: "hidden" });
 const firstStopped = first.locator('[data-cancelled-meshes="1"]');
 await firstStopped.getByText("Mesh loading stopped").waitFor();
 await count("second", "2");
 assert.equal(await forestConsumers(), 2);
 await firstStopped.getByRole("button", { name: "Resume mesh loading" }).click();
 await firstProgress.waitFor();
 await firstStopped.waitFor({ state: "hidden" });
 assert.equal(await forestConsumers(), 4);
 await first.getByRole("button", { name: "Finish forest" }).click();
 await firstProgress.waitFor({ state: "hidden" });
 await secondProgress.waitFor();
 await count("second", "1");
 await second.getByRole("button", { name: "Fail stone" }).click();
 await secondProgress.waitFor({ state: "hidden" });
 const failed = second.locator('[data-failed-meshes="1"]');
 await failed.getByText("Netze konnten nicht geladen werden").waitFor();
 assert.equal(await first.locator('[data-slot="world-mesh-failed"]').getAttribute("data-failed-meshes"), "0");
 assert.equal(await second.getByText("Forest loaded").count(), 2);
 await failed.getByRole("button", { name: "Netze erneut laden" }).click();
 await secondProgress.waitFor();
 await count("second", "1");
 assert.equal(await page.evaluate(() => (window as Window & { meshCacheInvalidations: () => number }).meshCacheInvalidations()), 1);
 await second.getByRole("button", { name: "Finish stone" }).click();
 await second.getByText("Stone loaded").first().waitFor();
 assert.equal(await second.getByText("Stone loaded").count(), 2);
 await secondProgress.waitFor({ state: "hidden" });
 await second.getByRole("button", { name: "Replace stone" }).click();
 await second.getByText("Replacement loaded").first().waitFor();
 await failed.waitFor({ state: "hidden" });
 await count("second", "0");
 const http = page.locator("#http");
 await http.getByRole("progressbar", { name: "Loading meshes" }).waitFor();
 assert.equal(await page.evaluate(() => (window as Window & { httpRequests: () => number }).httpRequests()), 1);
 await http.getByRole("button", { name: "Refuse HTTP" }).click();
 await http.getByText("Mesh loading failed").waitFor();
 assert.equal(await http.getByText("HTTP loaded").count(), 0);
 await http.getByRole("button", { name: "Retry mesh loading" }).click();
 await page.waitForFunction(() => (window as Window & { httpRequests: () => number }).httpRequests() === 2);
 await http.getByRole("button", { name: "Finish HTTP" }).click();
 await page.waitForFunction(() => document.querySelectorAll("#http span").length >= 2 && [...document.querySelectorAll("#http span")].filter(node => node.textContent === "HTTP loaded").length === 2);
 console.log("Seventeen shared state and six progress cases passed. Chromium verified duplicate sources, both locales, isolated mesh failures, scoped cancellation and resumption, one retry per failed URL and replacement recovery.");
} finally {
 await browser.close();
}
