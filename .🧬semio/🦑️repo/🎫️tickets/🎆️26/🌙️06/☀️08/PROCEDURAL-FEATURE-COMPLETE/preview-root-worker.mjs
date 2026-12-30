import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { chromium, expect } from "@playwright/test";
import { editorTransferTrace, publishBrowserProof } from "./browser-proof.mjs";
import { openParentControlledPageV1 } from "./poc-native-root-controller.mjs";
import { openNativeOriginV1 } from "./poc-native-origin-server.mjs";

const root = resolve(process.argv[2]);
const installed = join(root, "poc");
const listing = JSON.parse(await readFile(join(installed, "🔣️site.json"), "utf8"));
const mount = "/poc/";
const origin = await openNativeOriginV1({ root: installed, pagesRoot: root, mount }, editorTransferTrace(installed));
let browser;
try {
  browser = await chromium.launch({ args: ["--disable-gpu"] });
  const page = await browser.newPage({ locale: "de-DE", viewport: { width: 390, height: 844 } });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("response", response => { const url = new URL(response.url()); if (url.pathname.startsWith("/poc/") && response.status() >= 400) errors.push(response.status() + " " + url.pathname); });
  const url = new URL(origin.url);
  url.searchParams.set("locale", "de");
  const entry = await openParentControlledPageV1(page, { url, mount, stageFile: origin.stageFile });
  assert.equal(new URL(entry.initialWorker).pathname, "/sw.js");
  await expect(page.locator('meta[name="semio-trial-identity"]')).toHaveAttribute("content", listing.trialIdentity);
  const width = page.getByRole("slider", { name: "Breite", exact: true });
  await expect(width).toHaveValue("30"); await width.press("ArrowRight"); await expect(width).toHaveValue("31");
  const fileRows = entry.files.map(({ pathname, ...row }) => ({ path: pathname, ...row }));
  assert.deepEqual(errors, []);
  const proof = await publishBrowserProof(installed, { "preview-root-worker.json": JSON.stringify({ build: listing.build, rootWorker: "/sw.js", initialWorker: entry.initialWorker, activeWorker: entry.activeWorker, responses: fileRows }) + "\n", "preview-root-worker.png": await page.screenshot({ fullPage: true }) });
  console.log("Root-controlled preview used exact installed document, JavaScript and CSS:", proof, JSON.stringify(fileRows));
} finally {
  try { await browser?.close(); }
  finally { await origin.close(); }
}
