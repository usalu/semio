import assert from "node:assert/strict";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { browserArgs } from "../🔬️raster-check-driver.ts";
import { serveStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { installRasterNativeRefusalTraceV1 } from "./raster-native-refusal-trace.ts";

const folder = process.argv[2];
assert.ok(folder, "A packed Raster site is required");
assert.equal(process.env.RASTER_NATIVE_REFUSAL_PROBE, "1", "This isolated probe requires explicit activation");

const { server, origin } = await serveStaticSite(resolve(folder));
try {
  const browser = await chromium.launch({ headless: true, args: browserArgs });
  try {
    const page = await browser.newPage({ locale: "en-US" });
    const details: string[] = [];
    page.on("console", message => {
      if (/original-turn\.authority|RASTER-NATIVE-REFUSAL/u.test(message.text())) details.push(message.text());
    });
    await installRasterNativeRefusalTraceV1(page);
    const refusal = page.waitForEvent("console", {
      predicate: message => message.text().startsWith("[RASTER-NATIVE-REFUSAL]"),
      timeout: 30_000,
    });
    const [diagnostic] = await Promise.all([refusal, page.goto(origin, { waitUntil: "commit", timeout: 30_000 })]);
    const trace = JSON.parse(diagnostic.text().slice("[RASTER-NATIVE-REFUSAL] ".length));
    assert.deepEqual(trace.refusal, { tag: "authority", val: "invariant-violated" });
    assert.deepEqual(trace.spent, { copiedItems: "0", copiedBytes: "0", retainedCapacityBytes: "0", releasedBytes: "0" });
    assert.equal(trace.workUnits, "0");
    assert.ok(details.some(detail => detail.includes("original actor budget changed its supplied work or absolute deadline")), details.join("\n"));
    console.log("The native deadline invariant produced its existing wire refusal and precise diagnostic.");
  } finally {
    await browser.close();
  }
} finally {
  server.closeAllConnections();
  server.close();
}
