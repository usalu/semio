import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", "support-springs-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receiptUrl);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}
const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");

const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/⚙️engine/🖥️app-surface/🧪️tests/🧫️fixtures/support-springs.json"), "utf8"));
const { nodeId, spring } = fixture.dimensions[dimension];
const springFields = Object.keys(spring);
const targetFixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-support-target-authoring.json"), "utf8"))[dimension];
const options = Object.fromEntries(Object.entries(spring).map(([field, value]) => ["spring" + field[0].toUpperCase() + field[1], value]));
const supportRow = new RegExp("^[^ ]+ · " + nodeId + " · \\(none\\)", "i");
const labels = {
  tx: "Spring Kx (N/m)", ty: "Spring Ky (N/m)", tz: "Spring Kz (N/m)",
  rx: "Rotational Spring Rx (N·m/rad)", ry: "Rotational Spring Ry (N·m/rad)",
  rz: dimension === "2d" ? "Rotational Spring (N·m/rad)" : "Rotational Spring Rz (N·m/rad)",
};
async function select(row) {
  const match = await ctx.selectRow(row, { group: "Supports" });
  if (!match.ok) throw Error(match.why ?? "Could not select the authored support");
  const id = (await ctx.selection()).id;
  if (!id) throw Error("The authored support is missing its identity");
  return id;
}
async function control(axis) {
  const field = await ctx.field(labels[axis], ["support.spring-" + axis]);
  if (!field) throw Error("Missing spring input " + axis);
  return field;
}
async function inspect(expected) {
  for (const axis of springFields) {
    const raw = await ctx.readField(await control(axis));
    if (!raw) throw Error("No stored spring stiffness on " + axis);
    const actual = Number(raw);
    if (actual !== expected[axis]) throw Error(axis + " stored " + actual + " instead of " + expected[axis]);
  }
}
try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.workbench();
  const added = await ctx.runAction("addSupport", { nodeId, fixed: fixture.fixed, ...options }, {
    win: "model", timeout: 18_000,
    verify: { pre: () => ctx.groupCount("Supports"), post: async count => count !== null && await ctx.groupCount("Supports") === count + 1 },
  });
  if (!added.pass) throw Error(added.observed + " · " + (await ctx.page.getByRole("alert").allTextContents()).join(" · "));
  const id = await select(supportRow);
  await inspect(spring);
  steps.push("created one spring-only support with exact stiffness values");
  const updated = { ...spring };
  const identity = new RegExp("^" + id + "(?:\\s|$)");
  for (const axis of springFields) {
    updated[axis] = axis === "tx" ? fixture.editedTx : spring[axis] + 0.125;
    await ctx.setField(await control(axis), updated[axis]);
    await ctx.toSummary();
    if (await select(identity) !== id) throw Error("Spring edit changed the support ID");
    await inspect(updated);
    steps.push("edited exact " + axis + " stiffness without changing the other springs");
  }
  const newNode = targetFixture.node;
  const target = await ctx.field("Node", ["support.node"]);
  if (!target || !(await ctx.chooseOption(target.loc, new RegExp("^" + newNode + "$"))).ok) throw Error("Could not choose " + newNode);
  await ctx.toSummary();
  if (await select(identity) !== id) throw Error("Target change changed the support ID");
  const retargeted = await ctx.field("Node", ["support.node"]);
  if (!retargeted || await ctx.readField(retargeted) !== newNode) throw Error("Support did not move to " + newNode);
  await inspect(updated);
  steps.push("moved the same support to another node and retained all stiffnesses");
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  if (await ctx.until(async () => await ctx.rowLoc(identity).count() === 0, 20_000, 120) < 0) throw Error("The spring-only support was not removed");
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: "Undo", exact: true }).first().click();
  if (await select(identity) !== id) throw Error("Undo restored a different support");
  const restored = await ctx.field("Node", ["support.node"]);
  if (!restored || await ctx.readField(restored) !== newNode) throw Error("Undo did not restore the authored target");
  await inspect(updated);
  steps.push("removed and restored the exact support with Undo");
  const convert = ctx.inspTree().locator('[id$="support.convert-target.select"]');
  const destination = new RegExp("^" + targetFixture.option + "$", "i");
  const blocked = await ctx.chooseOption(convert, destination);
  if (!blocked.ok) throw Error("The authored boundary is unavailable: " + JSON.stringify(blocked.options));
  await ctx.toSummary();
  if (await select(identity) !== id) throw Error("Refusal changed the support ID");
  const afterRefusal = await ctx.field("Node", ["support.node"]);
  if (!afterRefusal || await ctx.readField(afterRefusal) !== newNode) throw Error("A stiffness crossed between point and distributed units");
  await inspect(updated);
  steps.push("kept the nodal target and stiffnesses when conversion would change their units");
  await ctx.setField(await control("tx"), 0);
  updated.tx = 0;
  await ctx.toSummary();
  await select(identity);
  await inspect(updated);
  const restraint = await ctx.field("Tx", ["support.tx"]);
  if (!restraint) throw Error("Missing translational restraint");
  await ctx.setField(restraint, true);
  for (const axis of springFields.filter(axis => axis !== "tx")) {
    await ctx.setField(await control(axis), 0);
    updated[axis] = 0;
    await ctx.toSummary();
    await select(identity);
    await inspect(updated);
  }
  const converted = await ctx.chooseOption(convert, destination);
  if (!converted.ok) throw Error("Could not select the authored boundary");
  const checkBoundary = async () => {
    if ((await ctx.selection()).id !== id) return false;
    const index = await ctx.field(dimension === "2d" ? "Edge" : "Face", [dimension === "2d" ? "support.edge-index" : "support.face-index"]);
    if (!index || (await ctx.readField(index)).toLowerCase() !== targetFixture.boundaryLabel.toLowerCase()) return false;
    const stored = await ctx.field("Tx", ["support.tx"]);
    return stored !== null && await ctx.readField(stored) === "true";
  };
  if (await ctx.until(checkBoundary, 15_000, 120) < 0) throw Error("The exact boundary and unchanged Tx restraint did not persist");
  steps.push("converted the same support to " + targetFixture.distributionId + " index " + targetFixture.index + " after explicitly clearing the springs");
  const history = ctx.historyPanel();
  await ctx.panel("History", true);
  await history.getByRole("button", { name: "Undo", exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
  if (await select(identity) !== id) throw Error("Undo changed the support ID");
  const undoTarget = await ctx.field("Node", ["support.node"]);
  if (!undoTarget || await ctx.readField(undoTarget) !== newNode) throw Error("Undo did not restore the nodal target");
  await inspect(updated);
  await ctx.panel("History", true);
  await history.getByRole("button", { name: "Redo", exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
  if (await ctx.until(checkBoundary, 15_000, 120) < 0) throw Error("Redo did not restore the exact boundary target");
  steps.push("Undo and Redo preserved the converted support ID and authored restraints");
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("support-springs-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
