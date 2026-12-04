import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { modelChecks } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/checks-model.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { writeGuestTrace } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";

const ids = ["edit.support-tx", "edit.solid-height", "edit.load-area-pressure", "edit.combination-add-term"];
const [href, tag, only] = process.argv.slice(2);
if (only !== undefined) assert.ok(ids.includes(only), "Unknown 3D edit check " + only);
const app = { ...APPS["3d"], url: href };
const model = modelChecks(app);
const checks = (only === undefined ? ids : [only]).map(id => {
  const match = model.find(check => check.id === id);
  assert.ok(match, `Missing FEM browser check ${id}`);
  return match;
});
if (href === "--list") {
  for (const id of ids) console.log(id);
  process.exit(0);
}
const url = new URL(href);
assert.equal(url.hostname, "127.0.0.1");
assert.equal(url.searchParams.get("plugin"), "fem3d");
assert.match(tag, /^[a-z0-9-]+$/u);

const out = fileURLToPath(new URL(`./🗑️generated/${tag}-edits/`, import.meta.url));
await mkdir(out, { recursive: true });
const browser = await chromium.launch();
const context = new Ctx(app, browser, { out, shots: out });
const failures = [];
const tracing = process.env.FEM_GUEST_TRACE === "1";
try {
  for (const check of checks) {
    try {
      await context.init();
      if (process.env.FEM_UI_TRACE === "1") {
        await context.page.route(url => {
          const path = decodeURIComponent(url.pathname);
          return path.endsWith("/🚚️handle-turn-drive/🟦️.ts") || path.endsWith("/🔁️contributions-refresh/🟦️.ts");
        }, async route => {
          const response = await route.fetch();
          let body = await response.text();
          const name = decodeURIComponent(new URL(route.request().url()).pathname);
          const calls = name.includes("handle-turn-drive") ? [
            ["notifySpawnedJobProgress(instanceId);", "job-listeners", "{ instanceId, listeners: spawnedJobProgressListeners.get(instanceId)?.size ?? 0 }"]
          ] : [
            ["const generation = ++refreshGenerationRef.current;", "refresh-start", "{ generation, scope: scopeArg.kind, replaceBodies }"] ,
            ["applyUiRefreshResponseToCache(cache, { ...response, windows: resolvedWindows, panels: resolvedPanels });", "body-cached", "{ generation, current: refreshGenerationRef.current, windows: resolvedWindows.map(node => node.key) }"] ,
            ["const sections = await hopTrace.timeAsync", "sections-start", "{ generation, current: refreshGenerationRef.current }"] ,
            ["const closeApplySpan = hopTrace.open", "refresh-dispatch", "{ generation, current: refreshGenerationRef.current }"]
          ];
          for (const [needle, stage, details] of calls) {
            if (!response.ok() || !body.includes(needle)) {
              console.log(JSON.stringify({ missingBoundary: stage, status: response.status(), name, type: response.headers()["content-type"] }));
              return route.fulfill({ response });
            }
            const log = "console.log('[FEM 3D HOST]', JSON.stringify({ stage: '" + stage + "', time: performance.now(), ..." + details + " })); ";
            const after = stage === "refresh-start" || stage === "body-cached";
            body = body.replaceAll(needle, after ? needle + " " + log : log + needle);
          }
          await route.fulfill({ response, body });
        });
        context.page.on("pageerror", error => console.error("[FEM 3D HOST PAGE ERROR]", error.message));
        context.page.on("console", message => {
          if (message.text().startsWith("[FEM 3D HOST]")) console.log(message.text());
        });
      }
      await context.boot(180000);
      const mark = context.mark();
      if (tracing) await writeGuestTrace(context.page, out + check.id + "-before.json");
      const result = await check.run(context);
      if (tracing) await writeGuestTrace(context.page, out + check.id + "-applied.json");
      assert.equal(result.pass, true, `${check.id}: ${result.observed}`);
      const settled = await context.until(async () => app.bootCaption.test(await context.caption()), 120000, 500);
      const caption = await context.caption();
      if (tracing) await writeGuestTrace(context.page, out + check.id + "-terminal.json");
      assert.ok(settled >= 0, `${check.id}: results remained unsettled (${caption})`);
      assert.equal(context.consoleSince(mark).fatal, 0, check.id);
      console.log(JSON.stringify({ id: check.id, observed: result.observed, settledCaption: caption }));
    } catch (error) {
      failures.push(check.id);
      console.error(JSON.stringify({ id: check.id, error: String(error) }));
    }
  }
} finally {
  await browser.close();
}
assert.deepEqual(failures, [], "One or more 3D edit checks failed");
