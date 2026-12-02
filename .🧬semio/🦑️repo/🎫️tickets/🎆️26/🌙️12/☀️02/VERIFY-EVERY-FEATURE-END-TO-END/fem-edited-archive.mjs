import assert from "node:assert/strict";
import { mkdir, stat, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { writeGuestTrace } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";

const [dimension, url, control] = process.argv.slice(2);
assert.ok(["2d", "3d"].includes(dimension) && url, "provide editor dimension and preview URL");
const app = { ...APPS[dimension], url };
const port = new URL(url).port;
const tracing = process.env.FEM_GUEST_TRACE === "1";
const committed = control === "--commit";
const pauseAfterCheckpoint = control === "--auto-gap";
const suppressLocalQuery = control === "--no-local-query";
const passiveImport = control === "--passive-import" || suppressLocalQuery;
const tag = process.env.FEM_ARCHIVE_TAG ?? "";
assert.match(tag, /^[a-z0-9-]*$/u);
const output = fileURLToPath(new URL(`./🗑️generated/fem-edited-archive-${dimension}-${port}${committed ? "-committed" : ""}${pauseAfterCheckpoint ? "-auto-gap" : ""}${suppressLocalQuery ? "-no-query" : passiveImport ? "-passive" : ""}${tracing ? "-trace" : ""}${tag ? `-${tag}` : ""}/`, import.meta.url));
await mkdir(output, { recursive: true });
const filename = `${output}edited.semio-archive`;
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  if (suppressLocalQuery) await ctx.context.route(url => decodeURIComponent(url.pathname).includes("⌨️registers-and-context-menu/🟦️.tsx"), async route => {
    const response = await route.fetch();
    const body = await response.text();
    const marker = "const readLocalInteraction = useCallback(async ({ plugin, instanceId, owner, source, revision }) => {";
    assert.ok(body.includes(marker), "local interaction capture boundary is present");
    const observation = "globalThis.__femProbeLocalQueryCount = (globalThis.__femProbeLocalQueryCount ?? 0) + 1; return null;";
    await route.fulfill({ response, body: body.replace(marker, marker + observation) });
  });
  if (pauseAfterCheckpoint) await ctx.context.route(url => decodeURIComponent(url.pathname).includes("📤️document-transfer-tabs/🔶️scope/🟦️.tsx"), async route => {
    const response = await route.fetch();
    const body = await response.text();
    const marker = "if (owner !== null) await core.onActionRef.current(checkpoint);";
    assert.ok(body.includes(marker), "automatic checkpoint publication boundary is present");
    const observed = `if (owner !== null) {
      const result = await core.onActionRef.current(checkpoint);
      console.info("Archive checkpoint returned", result.kind);
      const actor = [...(globalThis.__femProbeActors ?? [])].find(id => id.startsWith("fem#"));
      const take = globalThis.__semioGuestTraceTake;
      const before = actor && take ? await take(actor) : null;
      await new Promise(resolve => setTimeout(resolve, 1500));
      const after = actor && take ? await take(actor) : null;
      globalThis.__femArchiveCheckpointTraces = { before, after };
    }`;
    await route.fulfill({ response, body: body.replace(marker, observed) });
  });
  if (tracing) await ctx.context.route(/bridge\.js(?:\?|$)/, async route => {
    const response = await route.fetch(), body = await response.text();
    const marker = 'const entry = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: !0 } };';
    if (!body.includes(marker)) throw new Error("guest trace marker missing");
    await route.fulfill({ response, body: body.replace(marker, `if (/clock/i.test(iface) || /clock/i.test(name) || /^now/i.test(name)) return run.apply(target, args);\n    ${marker}`) });
  });
  await ctx.boot(180000);
  const coordinates = async () => {
    assert.ok((await ctx.selectRow(app.rows.node, { group: "Nodes" })).ok, "archive node selected");
    const field = await ctx.field("X", ["node.x"]);
    assert.ok(field, "node X available in Inspection");
    return Number(await ctx.readField(field));
  };
  const edit = async value => {
    const changed = await ctx.editField(app.rows.node, "X", { keys: ["node.x"], value, group: "Nodes" });
    assert.ok(changed.pass, changed.observed);
    assert.equal(await coordinates(), value);
    assert.ok(await ctx.solved(150000) >= 0, `node X ${value} converges`);
  };
  const original = await coordinates();
  const archived = original + 0.125;
  const replaced = original + 0.25;
  const marks = { boot: ctx.mark() };
  await edit(archived);
  marks.archived = ctx.mark();
  const counts = await ctx.counts();
  assert.ok(counts?.Nodes > 0, "archive model counts available");
  const downloaded = ctx.page.waitForEvent("download", { timeout: 60000 }).catch(() => null);
  const exported = await ctx.runAction("exportDocument", {});
  assert.ok(exported.pass, exported.observed);
  const download = await downloaded;
  assert.ok(download, "archive download starts");
  assert.match(download.suggestedFilename(), /\.semio-archive$/u);
  await download.saveAs(filename);
  const archiveBytes = (await stat(filename)).size;
  assert.ok(archiveBytes > 0, "archive contains data");
  marks.exported = ctx.mark();
  await edit(replaced);
  marks.replaced = ctx.mark();
  if (committed) {
    const checkpoint = await ctx.runAction("commitCheckpoint", {});
    assert.ok(checkpoint.pass, checkpoint.observed);
    await ctx.panel("History", true);
    const checkout = ctx.page.locator('[id="panel:framework.panel.history/framework.history.checkoutCheckpoint"]').first();
    assert.ok(await ctx.until(async () => (await checkout.count()) > 0 && (await checkout.getAttribute("aria-disabled")) !== "true", 30000, 300) >= 0, "predecessor checkpoint is available to check out");
    marks.committed = ctx.mark();
  }
  if (tracing) await writeGuestTrace(ctx.page, `${output}pre-import-trace.json`);
  const instance = ctx.page.locator("[data-surface-session-instance-id]").first();
  const predecessor = await instance.getAttribute("data-surface-session-instance-id");
  assert.ok(predecessor, "old editor instance is observable");
  const imported = await ctx.importFile(filename);
  assert.ok(imported.ok, imported.why);
  if (passiveImport) {
    await ctx.page.mouse.move(2, 2);
    assert.ok(await ctx.until(async () => {
      const current = await instance.getAttribute("data-surface-session-instance-id", { timeout: 1000 });
      return current && current !== predecessor;
    }, 120000, 250) >= 0, "successor surface is published before reselecting the node");
  }
  const restored = await ctx.until(async () => await coordinates() === archived, 60000, 300);
  assert.ok(restored >= 0, "archive restores edited coordinate after a different accepted edit");
  assert.deepEqual(await ctx.counts(), counts);
  assert.ok(await ctx.solved(150000) >= 0, "restored model settles");
  const consoleReport = ctx.consoleSince(0);
  if (pauseAfterCheckpoint) assert.ok(ctx.logs.some(row => row.text.includes("Archive checkpoint returned applied")), "automatic checkpoint returned before the diagnostic gap");
  const suppressedQueries = suppressLocalQuery ? await ctx.page.evaluate(() => globalThis.__femProbeLocalQueryCount ?? 0) : 0;
  assert.ok(!suppressLocalQuery || suppressedQueries > 0, "local interaction reads were suppressed only in the diagnostic control");
  console.log(JSON.stringify({ dimension, committed, pauseAfterCheckpoint, passiveImport, suppressedQueries, predecessor, successor: await instance.getAttribute("data-surface-session-instance-id"), original, archived, replaced, restored: await coordinates(), counts, caption: await ctx.caption(), archiveBytes, consoleReport, marks }));
  assert.equal(consoleReport.fatal, 0, "no fatal browser errors");
} finally {
  if (tracing) await writeGuestTrace(ctx.page, `${output}guest-trace.json`).catch(error => console.error("trace capture:", error));
  if (tracing && pauseAfterCheckpoint) {
    const gap = await ctx.page.evaluate(() => JSON.stringify(globalThis.__femArchiveCheckpointTraces ?? null));
    await writeFile(`${output}closing-gap.json`, gap);
  }
  await writeFile(`${output}console.json`, JSON.stringify(ctx.logs, null, 2));
  await browser.close();
}
