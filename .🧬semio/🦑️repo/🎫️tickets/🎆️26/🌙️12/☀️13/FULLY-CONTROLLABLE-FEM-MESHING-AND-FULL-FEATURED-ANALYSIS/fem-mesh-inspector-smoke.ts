import { mkdirSync, writeFileSync } from "node:fs";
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
const out = join(import.meta.dir, "🗑️generated", "mesh-inspector-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receipt);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || !data.wasmSha256 || !/^[0-9a-f]{64}$/.test(data.wasmSha256)) throw Error("Missing component receipt");
  return data.wasmSha256;
}

const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const group = "Local Mesh Sizes";
const steps: string[] = [];
const rows = () => ctx.page.locator('[role="treeitem"][id*="scope:"][id*="8:meshSize"]');
const rowIds = async () => await rows().evaluateAll(nodes => nodes.map(node => node.id));
const browserBuild = await digest();

try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.expandGroup(group);
  const initial = new Set(await rowIds());
  const nodeId = dimension === "2d" ? "n2" : "n20_l1";
  const picked = await ctx.selectRow(new RegExp("^" + nodeId + "(?:[ ]|$)"), { group: "Nodes" });
  if (!picked.ok) throw Error(picked.why ?? "Could not select the mesh-size target node");
  await ctx.inspTree().getByRole("treeitem", { name: "Add Node Size", exact: true }).click();
  let created = "";
  if (await ctx.until(async () => {
    created = (await rowIds()).find((id: string) => !initial.has(id)) ?? "";
    return Boolean(created);
  }, 20_000, 120) < 0) throw Error("Contextual creation did not publish an artifact row");
  const meshId = created.match(/:(ms[0-9]+)$/)?.[1];
  if (!meshId) throw Error("The new override has an unexpected identity: " + created);
  const row = new RegExp("^" + meshId + "(?:[ ]|$)");
  async function select() {
    const picked = await ctx.selectRow(row, { group });
    if (!picked.ok || (await ctx.selection()).id !== meshId) throw Error("Inspection did not retain the exact override identity");
  }
  await select();
  const inspector = () => ctx.inspTree();
  const target = () => inspector().getByRole("combobox", { name: "Target ID", exact: true });
  if ((await target().textContent())?.trim() !== nodeId) throw Error("Contextual creation targeted a different node");
  const editedSize = 0.375;
  const size = () => inspector().getByRole("spinbutton", { name: "Mesh Size", exact: true });
  await size().fill(String(editedSize));
  await size().press("Enter");
  await ctx.toSummary();
  await select();
  if (Number(await size().inputValue()) !== editedSize) throw Error("Inspector edit did not persist");
  steps.push("created an override from node Inspection and edited its exact stable identity");
  const point = dimension === "2d" ? [11, 2.8] : [11, 1, 0.2];
  const retarget = inspector().getByRole("textbox", { name: "Move mesh size to · Point", exact: true });
  await retarget.fill(JSON.stringify(point));
  await retarget.press("Tab");
  const x = () => inspector().getByRole("spinbutton", { name: "X", exact: true });
  if (await ctx.until(async () => await x().count() > 0 && Number(await x().inputValue()) === point[0], 20_000, 120) < 0) throw Error("Point retarget did not publish the exact coordinate");
  if ((await ctx.selection()).id !== meshId) throw Error("Retargeting replaced the selected identity");
  await inspector().getByRole("treeitem", { name: "Remove", exact: true }).click();
  if (await ctx.until(async () => !(await rowIds()).includes(created), 20_000, 120) < 0) throw Error("Inspector Remove did not retire the selected row");
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: "Undo", exact: true }).first().click();
  await select();
  if (Number(await x().inputValue()) !== point[0] || Number(await size().inputValue()) !== editedSize) throw Error("Undo did not restore the authored target and size");
  steps.push("retargeted, removed and restored the same point override by Undo");
  if (await digest() !== browserBuild) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256: browserBuild, steps }, null, 2));
  console.log("PASS " + dimension + ": " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256: browserBuild, steps, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("mesh-inspector-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
