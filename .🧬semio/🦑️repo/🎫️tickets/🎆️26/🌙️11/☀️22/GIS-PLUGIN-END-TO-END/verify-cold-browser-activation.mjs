import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import { chromium } from "playwright";

const url = new URL(process.argv[2]);
assert.equal(url.protocol, "http:");
assert.equal(url.hostname, "127.0.0.1");
assert.equal(url.pathname, "/");
assert(!url.username && !url.password && !url.search && !url.hash);

const generated = join(import.meta.dirname, "🗑️generated");
await mkdir(generated, { recursive: true });
const profile = await mkdtemp(join(generated, "gis-act-"));
const activation = { kind: "event", event: "on-artifact-kind:s.gis.gisterrain" };
const errors = [];
let context;
try {
  context = await chromium.launchPersistentContext(profile, {
    channel: "chrome",
    headless: true,
    args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
  });
  const page = context.pages()[0] ?? await context.newPage();
  let navigations = 0;
  page.on("pageerror", error => errors.push(error.message));
  page.on("framenavigated", frame => {
    if (frame === page.mainFrame()) navigations += 1;
  });
  const response = await page.goto(url.href, { waitUntil: "domcontentloaded" });
  assert(response?.ok(), "The owned normal s shell must answer");
  await page.locator("[data-semio-os-ready][data-history-json]").waitFor({ timeout: 90_000 });
  await page.waitForFunction(() => typeof globalThis.semioReactActivateOnDemand === "function", undefined, { timeout: 90_000 });
  const before = navigations;
  console.log(JSON.stringify({ event: "request-gis-from-browser", url: page.url(), activation }));
  const outcome = await page.evaluate(async activation => {
    const work = globalThis.semioReactActivateOnDemand(JSON.stringify(activation));
    const deadline = AbortSignal.timeout(7_200_000);
    const expired = new Promise((_, reject) => {
      deadline.addEventListener("abort", () => reject(new Error("GIS activation exceeded two hours")), { once: true });
    });
    return JSON.parse(await Promise.race([work, expired]));
  }, activation);
  console.log(JSON.stringify({ event: "gis-browser-activation-settled", outcome, errors, navigations }));
  assert.deepEqual(outcome.requested, ["gis"]);
  assert(outcome.active.includes("gis"), "The browser must report GIS active");
  assert.deepEqual(outcome.unavailable, []);
  assert.deepEqual(outcome.cancelled, []);
  assert.equal(navigations, before, "The browser must remain mounted during GIS publication");
  assert.deepEqual(errors, []);
} finally {
  await context?.close();
  await rm(profile, { recursive: true, force: true });
}
