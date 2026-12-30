/** 📡️ Measures the resources observed before Note renders its first canvas block. */
import { writeFile } from "node:fs/promises";
import { performance } from "node:perf_hooks";
import { chromium } from "playwright";
import { canvasSelector, servedSiteIdentity } from "./🐍️journey-lib.mjs";
import { requestFailureIsFault, trackBrowserOrigin, trackMatrixPage } from "./📦️browser-matrix-policy.mjs";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";
import { releaseUrl } from "./📦️site-evidence.mjs";

const url = new URL(process.env.SEMIO_PROBE_URL ?? "http://127.0.0.1:6082/");
const revision = url.href === releaseUrl ? releaseBrowserRevision() : undefined;
const identity = await servedSiteIdentity(url.href);
if (!identity) throw new Error("Missing served Note identity");
if (identity.profile === "release" && url.href !== releaseUrl) throw new Error("Run the release transfer measurement on the qualification origin");
const browser = await chromium.launch();
const context = await browser.newContext({ locale: "en-US" });
const page = await context.newPage();
const requests = new Map();
const failures = [];
const started = performance.now();
trackMatrixPage(page, failures);
trackBrowserOrigin(context, url.href, (kind, detail) => failures.push(`${kind}: ${detail}`));
context.on("request", (request) => {
  if (new URL(request.url()).origin !== url.origin) return;
  requests.set(request, { path: decodeURI(new URL(request.url()).pathname), type: request.resourceType(), startMs: performance.now() - started });
});
context.on("response", (response) => {
  if (response.status() >= 400) failures.push(`http: ${response.status()} ${response.url()}`);
  const row = requests.get(response.request());
  if (!row) return;
  const headers = response.headers();
  row.status = response.status();
  row.contentLength = headers["content-length"] ? Number(headers["content-length"]) : null;
  row.contentEncoding = headers["content-encoding"] ?? null;
});
context.on("requestfinished", (request) => {
  const row = requests.get(request);
  if (row) row.finishedMs = performance.now() - started;
});
context.on("requestfailed", (request) => {
  const failure = request.failure()?.errorText ?? "";
  if (requestFailureIsFault(failure)) failures.push(`requestfailed: ${request.url()} ${failure}`);
});
try {
  await page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 30_000 });
  await page.locator(`${canvasSelector} [data-ink-world] [data-ink-block-id]`).first().waitFor({ timeout: 30_000 });
  const readyMs = performance.now() - started;
  const cutoff = [...requests].map(([request, row]) => [request, { ...row }]);
  const startupFailures = [...new Set(failures)];
  const resources = await Promise.all(cutoff.map(async ([request, row]) => {
    const sizes = row.finishedMs === undefined ? null : await request.sizes().catch(() => null);
    const bodySize = sizes?.responseBodySize;
    return { ...row, finishedBeforeReady: row.finishedMs !== undefined && row.finishedMs <= readyMs, responseBodyBytes: bodySize !== undefined && bodySize >= 0 ? bodySize : null };
  }));
  const again = await servedSiteIdentity(url.href);
  if (again?.artifact !== identity.artifact || again.profile !== identity.profile) throw new Error("Served identity changed during probe");
  if (identity.profile === "release" && revision !== releaseBrowserRevision()) throw new Error("Browser harness changed during measurement");
  const beforeReady = resources.filter((row) => row.finishedBeforeReady);
  const unique = new Map(beforeReady.map((row) => [row.path, row]));
  const summary = {
    requests: resources.length,
    uniqueBeforeReady: unique.size,
    knownBodyBytesBeforeReady: beforeReady.reduce((total, row) => total + (row.responseBodyBytes ?? 0), 0),
    uniqueContentLengthBeforeReady: [...unique.values()].reduce((total, row) => total + (row.contentLength ?? 0), 0),
  };
  const endMs = performance.now() - started;
  const report = { url: url.href, identity, revision, readyMs, endMs, failures: startupFailures, summary, resources };
  const filename = `cold-editor-transfer-${identity.profile}.json`;
  await writeFile(new URL(`./🗑️generated/${filename}`, import.meta.url), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify({ identity, readyMs, endMs, failures: startupFailures, ...summary }));
  if (startupFailures.length || summary.knownBodyBytesBeforeReady <= 0) process.exitCode = 1;
} finally {
  await browser.close();
}
