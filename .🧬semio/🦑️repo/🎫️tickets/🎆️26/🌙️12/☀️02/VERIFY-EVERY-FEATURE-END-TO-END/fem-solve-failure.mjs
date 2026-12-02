import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx, esc } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { writeGuestTrace } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";

const browser = await chromium.launch();
const urlArg = process.argv.find(arg => arg.startsWith("--url="));
const preview = urlArg ? new URL(urlArg.slice("--url=".length)) : null;
if (preview && (preview.protocol !== "http:" || !["127.0.0.1", "localhost", "[::1]"].includes(preview.hostname))) throw new Error("preview URL must use loopback HTTP");
const batch = process.argv.includes("--batch");
const single = process.argv.includes("--single");
const tracing = process.env.FEM_GUEST_TRACE === "1";
const filterClock = process.env.FEM_GUEST_TRACE_FILTER_CLOCK === "1";
const output = fileURLToPath(new URL(`./🗑️generated/fem-solve-${preview ? `preview-${preview.port || "80"}-` : ""}${single ? "single" : batch ? "batch" : "sequential"}${tracing ? "-trace" : ""}${filterClock ? "-filtered" : ""}`, import.meta.url));
const ctx = new Ctx({ ...APPS["3d"], ...(preview ? { url: preview.href } : {}) }, browser, { out: output, shots: output });
try {
  await ctx.init();
  if (tracing && filterClock) await ctx.context.route(/bridge\.js(?:\?|$)/, async route => {
    const response = await route.fetch();
    const body = await response.text();
    const marker = "const entry = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: !0 } };";
    if (!body.includes(marker)) throw new Error("guest trace recorder marker missing");
    console.log(JSON.stringify({ clockTraceFilter: true, url: route.request().url() }));
    await route.fulfill({ response, body: body.replace(marker, `if (side === "import" && name === "operationClockUs") return run.apply(target, args);\n    ${marker}`) });
  });
  await ctx.boot(180000);
  const supportCount = async () => (await ctx.groupCount("Supports")) ?? 0;
  const baseline = await supportCount();
  const ids = await ctx.entityIds("Supports");
  assert.ok(baseline > 0, "Demo starts with supports");
  assert.equal(new Set(ids).size, baseline, "every authored support is visible");
  const initialCaption = await ctx.caption();
  console.log(JSON.stringify({ initialCaption, baseline, ids }));

  const supportRow = id => new RegExp(`^${esc(id)}(?:\\s|$)`);
  if (batch) {
    assert.ok((await ctx.selectRow(supportRow(ids[0]), { group: "Supports" })).ok, "first support selected");
    for (const [index, id] of ids.slice(1).entries()) {
      const row = await ctx.findRow(supportRow(id));
      assert.ok(row, `support ${id} is visible`);
      await row.click({ modifiers: ["Shift"] });
      assert.ok(await ctx.until(async () => (await ctx.selection()).n === index + 2, 15000) >= 0, `add support ${id} to selection`);
    }
    const removed = await ctx.runAction("removeSelection", {}, { verify: { pre: supportCount, post: async () => await supportCount() === 0 } });
    assert.ok(removed.pass, removed.observed);
    console.log(JSON.stringify({ deletedTogether: ids.length, remaining: await supportCount(), caption: await ctx.caption() }));
  } else {
    for (const [index, id] of (single ? ids.slice(0, 1) : ids).entries()) {
      const row = await ctx.selectRow(supportRow(id), { group: "Supports" });
      assert.ok(row.ok, `select support ${id}`);
      assert.equal(row.sel.id, id, `inspect support ${id}`);
      await ctx.btn("Delete").last().click({ timeout: 10000 });
      const remaining = baseline - index - 1;
      assert.ok(await ctx.until(async () => await supportCount() === remaining, 45000) >= 0, `delete support ${id}`);
      console.log(JSON.stringify({ deleted: id, remaining, caption: await ctx.caption() }));
    }
  }

  const errorLine = async () => (await ctx.text()).split("\n").find(line => /\b(?:Analysis error|Analysis failed|Diverged|fem3d\.numerical-(?:pcg-unconverged|unrestrained))\b/i.test(line));
  const failed = single ? await ctx.solved(120000) : await ctx.until(errorLine, 120000, 550);
  console.log(JSON.stringify({ unsupportedCaption: await ctx.caption(), analysisError: await errorLine(), terminalAfterMilliseconds: failed, single }));
  await ctx.shot("unsupported-model");
  if (tracing) await writeGuestTrace(ctx.page, `${output}/guest-trace.json`);

  for (let count = batch || single ? baseline : 1; count <= baseline; count++) {
    const undone = await ctx.runAction("undo", {}, { verify: { pre: supportCount, post: async () => await supportCount() === count } });
    assert.ok(undone.pass, `undo support deletion ${count}: ${undone.observed}`);
  }
  const recovered = await ctx.solved(150000);
  console.log(JSON.stringify({ restoredSupports: await supportCount(), recoveredCaption: await ctx.caption(), recoveredAfterMilliseconds: recovered }));
  assert.ok(failed >= 0, single ? "the single-support edit settles" : "the current unsupported model publishes an analysis failure");
  assert.ok(recovered >= 0, "the model solves after restoring the supports");
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
} finally {
  await browser.close();
}
