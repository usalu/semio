import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { checkScopedBimRouteResultV1, startScopedBimProxyV1 } from "./bim-scoped-route-proxy.ts";

/** 🌐 Boots a real sealed editor and exports its native model through the scoped package route. */
export async function scopedBimRouteBrowserV1(origin: string, output: string, component: string, signal: AbortSignal) {
  assert.match(component, /^[0-9a-f]{64}$/u);
  const host = await startScopedBimProxyV1(new URL(origin), signal);
  try {
    const { browser, page, errors } = await launchEditorPage("en");
    try {
      const driver = createDriver(page, host.origin, output);
      await driver.boot();
      const model = JSON.parse((await driver.download("scoped-route-native.json", () =>
        driver.action("plan", "exportModel", { format: "json" }))).toString("utf8"));
      assert.ok(model && typeof model.storeys === "object" && model.storeys !== null, "BIM model did not mount");
      assert.deepEqual(errors, []);
      const results = checkScopedBimRouteResultV1({ packageRoute: host.packageRoute, mounted: true, requests: host.requests() });
      await writeFile(join(output, "scoped-route-result.json"), JSON.stringify({ component, results }) + "\n", { flag: "wx" });
    } finally { await browser.close(); }
  } finally { host.close(); }
}

if (import.meta.main) {
  const { BIM_SMOKE_URL: origin, BIM_SMOKE_OUTPUT_DIR: output, BIM_SMOKE_COMPONENT_SHA256: component } = process.env;
  assert.ok(origin && output && component && process.env.BIM_COMPACT_SITE === "1", "Expected a sealed BIM candidate");
  await scopedBimRouteBrowserV1(origin, output, component, AbortSignal.timeout(600_000));
}
