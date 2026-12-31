import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { parseAuthoredSiteAuditV1 } from "./📜️authored-site-pins.mjs";
import { verifyAuthoredCoreRouteInPageV1 } from "./📜️authored-core-route.mjs";

/** 🪪️ Authenticates the same browser route used by the standalone focused journeys. */
export async function focusedBrowserCoreV1(browser, origin) {
  const path = process.env.SEMIO_REMODEL_VERIFICATION_AUDIT;
  if (!path) return undefined;
  const audit = parseAuthoredSiteAuditV1(JSON.parse(await readFile(path, "utf8")), process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256);
  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.goto(origin, { waitUntil: "domcontentloaded", timeout: 30_000 });
    await page.waitForFunction(() => typeof globalThis.__semioRoutes === "function", null, { timeout: 30_000 });
    const url = new URL("/" + audit.core.path.split("/").map(encodeURIComponent).join("/"), origin);
    const browserRoute = await page.evaluate(verifyAuthoredCoreRouteInPageV1, { url: url.href, split: audit.core.format === "split-gzip", gzip: true, sha256: audit.core.sha256, bytes: audit.core.bytes });
    return { candidateReceiptSha256: audit.candidateReceiptSha256, runtimeManifestSha256: audit.runtimeManifestSha256, sha256: audit.core.sha256, browserRoute };
  } finally { await context.close(); }
}

/** 🔐️ Hashes an artifact without materializing it in a second buffer. */
export async function focusedFileSha256V1(path, signal) {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path, { signal })) hash.update(chunk);
  return hash.digest("hex");
}
