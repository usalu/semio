import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [dimension, address, label] = process.argv.slice(2);
assert.ok(["2d", "3d"].includes(dimension));
assert.match(label ?? "", /^[a-z0-9-]+$/u);
const url = new URL(address);
assert.equal(url.hostname, "127.0.0.1");
url.searchParams.set("plugin", "fem" + dimension);
url.searchParams.set("role", "editor");
const app = { ...APPS[dimension], url: url.href };
const out = fileURLToPath(new URL("./🗑️generated/" + label + "/", import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out, shots: out });
const evidence = { dimension, url: app.url };

async function coordinate() {
  const selected = await ctx.selectRow(app.rows.node, { group: "Nodes" });
  assert.ok(selected.ok, "the edited node is available");
  const field = await ctx.field("X", ["node.x"]);
  assert.ok(field, "node X is present in Inspection");
  return Number(await ctx.readField(field));
}

async function switchRole(button, expected) {
  await button.click({ timeout: 15000 });
  const reached = await ctx.until(async () => await button.getAttribute("aria-pressed") === "true", 90000, 300);
  assert.ok(reached >= 0, expected + " role became active");
}

try {
  await ctx.init();
  await ctx.boot(180000);
  evidence.original = await coordinate();
  evidence.edited = evidence.original + 0.125;
  const changed = await ctx.editField(app.rows.node, "X", { keys: ["node.x"], value: evidence.edited, group: "Nodes" });
  assert.ok(changed.pass, changed.observed);
  assert.equal(await coordinate(), evidence.edited);
  assert.ok(await ctx.solved(150000) >= 0, "the edited model settles");
  const roles = ctx.page.locator('[id="playground.navbar.roles"]');
  const editor = roles.locator('[data-role="editor"]');
  const viewer = roles.locator('[data-role="viewer"]');
  await switchRole(viewer, "Viewer");
  const results = ctx.page.getByRole("tab", { name: "Results", exact: true });
  await results.first().waitFor({ state: "detached", timeout: 60000 });
  const canvas = dimension === "2d" ? ".semio-canvas-2d-host canvas" : ".semio-world-3d-host canvas";
  await ctx.page.locator(canvas).filter({ visible: true }).first().waitFor({ timeout: 65000 });
  evidence.viewerCaption = await ctx.caption();
  await switchRole(editor, "Editor");
  assert.ok(await ctx.until(async () => (await ctx.bootState()).ready, 120000, 500) >= 0, "the Editor restored its windows");
  await ctx.openWorkbench();
  evidence.restored = await coordinate();
  assert.equal(evidence.restored, evidence.edited, "the accepted coordinate survived the role round trip");
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
  console.log(JSON.stringify(evidence));
} catch (error) {
  evidence.failure = String(error);
  throw error;
} finally {
  evidence.console = ctx.logs.filter(row => row.type === "error" || row.type === "pageerror" || row.type === "warning").slice(-40);
  await writeFile(out + "/evidence.json", JSON.stringify(evidence, null, 2));
  await browser.close();
}
