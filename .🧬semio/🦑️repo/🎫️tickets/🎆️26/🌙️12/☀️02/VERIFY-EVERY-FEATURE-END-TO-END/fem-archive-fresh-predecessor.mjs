import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const output = fileURLToPath(new URL("./🗑️generated/fem-archive-fresh-predecessor-6101/", import.meta.url));
const file = fileURLToPath(new URL("./🗑️generated/fem-edited-archive-3d-6101/edited.semio-archive", import.meta.url));
await mkdir(output, { recursive: true });
const app = { ...APPS["3d"], url: "http://127.0.0.1:6101/" };
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  await ctx.boot(180000);
  const x = async () => {
    assert.ok((await ctx.selectRow(app.rows.node, { group: "Nodes" })).ok);
    const field = await ctx.field("X", ["node.x"]);
    assert.ok(field);
    return Number(await ctx.readField(field));
  };
  const before = await x();
  assert.equal(before, 10, "fresh predecessor has its unedited coordinate");
  const result = await ctx.importFile(file);
  assert.ok(result.ok, result.why);
  const restoredAfter = await ctx.until(async () => await x() === 10.125, 60000, 300);
  assert.ok(restoredAfter >= 0, "edited archive restores its coordinate");
  const solvedAfter = await ctx.solved(150000);
  assert.ok(solvedAfter >= 0, "restored model settles");
  const consoleReport = ctx.consoleSince(0);
  console.log(JSON.stringify({ before, restored: await x(), restoredAfter, solvedAfter, caption: await ctx.caption(), counts: await ctx.counts(), consoleReport }));
  assert.equal(consoleReport.fatal, 0, "predecessor retires without fatal errors");
} finally {
  await writeFile(`${output}console.json`, JSON.stringify(ctx.logs, null, 2));
  await browser.close();
}
