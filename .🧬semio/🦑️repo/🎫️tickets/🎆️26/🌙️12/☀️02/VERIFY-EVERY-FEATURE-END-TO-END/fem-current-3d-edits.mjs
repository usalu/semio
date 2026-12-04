import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { modelChecks } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/checks-model.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const ids = ["edit.support-tx", "edit.solid-height", "edit.load-area-pressure", "edit.combination-add-term"];
const [href, tag] = process.argv.slice(2);
const app = { ...APPS["3d"], url: href };
const model = modelChecks(app);
const checks = ids.map(id => {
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
try {
  for (const check of checks) {
    try {
      await context.init();
      await context.boot(180000);
      const mark = context.mark();
      const result = await check.run(context);
      assert.equal(result.pass, true, `${check.id}: ${result.observed}`);
      const settled = await context.until(async () => app.bootCaption.test(await context.caption()), 120000, 500);
      assert.ok(settled >= 0, `${check.id}: results remained unsettled`);
      assert.equal(context.consoleSince(mark).fatal, 0, check.id);
      console.log(JSON.stringify({ id: check.id, observed: result.observed, settledCaption: await context.caption() }));
    } catch (error) {
      failures.push(check.id);
      console.error(JSON.stringify({ id: check.id, error: String(error) }));
    }
  }
} finally {
  await browser.close();
}
assert.deepEqual(failures, [], "One or more 3D edit checks failed");
