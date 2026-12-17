import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { verifyLoadOwner } from "./fem-load-browser-lifecycle";

const [dimension, address, route = "command"] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
if (route !== "command" && route !== "inspector") throw Error("Choose command or inspector");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const matrix = join(resolve(import.meta.dir, "../../../../../../.."), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-thermal-load-lifecycle.json"), "utf8"));
const out = join(import.meta.dir, "🗑️generated", "thermal-load-" + dimension + "-" + url.port + (route === "inspector" ? "-inspector" : ""));
mkdirSync(out, { recursive: true });
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);

async function digest() {
  const response = await fetch(receipt);
  const identity = await response.json();
  if (!response.ok || !/^[0-9a-f]{64}$/.test(identity.wasmSha256)) throw Error("Missing component receipt");
  return identity.wasmSha256;
}

const wasmSha256 = await digest();
if (process.env.FEM_EXPECTED_DIGEST && process.env.FEM_EXPECTED_DIGEST !== wasmSha256) throw Error("Unexpected serving component");
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps: string[] = [];
const observations: { argument: string; target: string; id: string; values: number[]; cases: string[] }[] = [];

async function field(label: string, key: string) {
  const found = await ctx.field(label, [key]);
  if (!found) throw Error("Missing Inspector field " + key);
  return found;
}

async function caseRows() {
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Load Cases");
  for (const name of [fixture.caseName, fixture.newCase]) {
    const row = await ctx.findRow(new RegExp("^" + name + "\\b"));
    if (!row) throw Error("Missing load case " + name);
    if (await row.getAttribute("aria-expanded") === "false") {
      await row.click();
      if (await ctx.until(async () => await row.getAttribute("aria-expanded") === "true", 5000, 100) < 0) throw Error("Could not expand " + name);
    }
  }
}

async function temperature(expected: number) {
  let actual = "";
  const ready = await ctx.until(async () => {
    actual = (await ctx.readField(await field("Temperature Change (K)", "load.delta-t"))).trim();
    return actual !== "" && Number(actual) === expected;
  }, 12_000, 120);
  if (ready < 0) throw Error("Inspector did not publish " + expected + " K");
  return Number(actual);
}

async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
}

async function thermalDialog(argument: string, target: string) {
  const [group, pickerName, title] = fixture.inspector[dimension][argument];
  const selected = await ctx.selectRow(new RegExp("^" + target + "(?:\\s|$)"), { group });
  if (!selected.ok || selected.sel?.id !== target) throw Error("Could not select " + target + " from " + group);
  const picker = ctx.inspTree().getByRole("treeitem", { name: pickerName, exact: true });
  if (await picker.getAttribute("aria-expanded") !== "true") await picker.click();
  const loadCase = ctx.inspTree().locator('[id*=".add-thermal.option."], [id*=".add-thermal-load.option."], [id*=".add-member-thermal-load.option."]').getByText(fixture.caseName + " (" + fixture.caseId + ")", { exact: true }).last();
  if (await ctx.until(async () => await loadCase.isVisible(), 5000, 100) < 0) {
    const mounted = await ctx.inspTree().getByRole("treeitem").evaluateAll(rows => rows.map(row => [row.id, row.textContent?.trim(), row.getAttribute("aria-expanded")]));
    throw Error("Could not resolve the authored case option " + JSON.stringify(mounted));
  }
  await loadCase.click({ timeout: 10_000 });
  const dialog = ctx.page.getByRole("dialog").filter({ hasText: title });
  await dialog.waitFor({ state: "visible", timeout: 10_000 });
  return dialog;
}

try {
  await ctx.init();
  await ctx.boot(90_000);
  await ctx.workbench();
  ctx.verbKinds = new Map([["addThermalLoad", "command"]]);
  for (const [argument, target] of Object.entries(fixture[dimension])) {
    await caseRows();
    const row = new RegExp("^Thermal load .* K @ " + target + "(?:\\s|$)");
    const ids = (): Promise<string[]> => ctx.artTree().getByText(row).evaluateAll(elements => [...new Set(elements.map(element => element.closest('[role="treeitem"]')?.id).filter(Boolean))]);
    const original = new Set(await ids());
    let detail = "";
    if (route === "inspector") {
      const abandoned = await thermalDialog(argument, String(target));
      await abandoned.getByRole("spinbutton", { name: "Temperature Change (K)", exact: true }).fill(String(fixture.edited));
      await abandoned.getByRole("button", { name: "Cancel", exact: true }).click();
      await abandoned.waitFor({ state: "hidden", timeout: 10_000 });
      await caseRows();
      if ((await ids()).some(id => !original.has(id))) throw Error("Cancelling the thermal load published a document mutation");
      const dialog = await thermalDialog(argument, String(target));
      await dialog.getByRole("spinbutton", { name: "Temperature Change (K)", exact: true }).fill(String(fixture.initial));
      await dialog.getByRole("button", { name: "Add Load", exact: true }).click();
      await dialog.waitFor({ state: "hidden", timeout: 15_000 });
      detail = "from Inspector";
    } else {
      const targets = Object.fromEntries(Object.keys(fixture[dimension]).map(key => [key, key === argument ? target : ""]));
      const result = await ctx.runAction("addThermalLoad", { ...targets, deltaT: fixture.initial, caseId: fixture.caseId }, { win: "model" });
      detail = result.observed;
      if (!result.pass || !detail.includes("via command")) throw Error(detail + " " + JSON.stringify(await ctx.alerts()));
    }
    await caseRows();
    await ctx.findRow(row);
    let created: string[] = [];
    if (await ctx.until(async () => (created = (await ids()).filter(id => !original.has(id))).length === 1, 15_000, 120) < 0) throw Error("Could not add " + target + " " + detail + " " + JSON.stringify(await ctx.alerts()));
    await ctx.page.locator("[id=" + JSON.stringify(created[0]) + "]").click();
    let id = "";
    if (await ctx.until(async () => {
      id = (await ctx.selection()).id ?? "";
      return !!id && created[0].endsWith(Buffer.byteLength(id, "utf8") + ":" + id);
    }, 12_000, 120) < 0) throw Error("Could not select the new thermal load");
    async function owner(caseName: string) {
      await verifyLoadOwner(ctx, row, caseName, id);
      return (await ctx.readField(await field("Load Case", "load.case"))).trim();
    }
    const initialCase = await owner(fixture.caseName);
    const initial = await temperature(fixture.initial);
    steps.push(argument + " " + route + " created " + target);
    await ctx.setField(await field("Temperature Change (K)", "load.delta-t"), fixture.edited);
    const edited = await temperature(fixture.edited);
    const move = await ctx.chooseOption((await field("Load Case", "load.case")).loc, new RegExp("^" + fixture.newCase + "$"));
    if (!move.ok) throw Error("Could not move the load " + JSON.stringify(move.options));
    const moved = await owner(fixture.newCase);
    await history("Undo");
    const undone = await owner(fixture.caseName);
    await history("Redo");
    const redone = await owner(fixture.newCase);
    await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
    await caseRows();
    const suffix = Buffer.byteLength(id, "utf8") + ":" + id;
    if (await ctx.until(async () => !(await ids()).some(domId => domId.endsWith(suffix)), 15_000, 120) < 0) throw Error("Thermal load remained after deletion");
    await history("Undo");
    const restored = await owner(fixture.newCase);
    observations.push({ argument, target: String(target), id, values: [initial, edited, await temperature(fixture.edited)], cases: [initialCase, moved, undone, redone, restored] });
    steps.push(argument + " signed Inspector edit, case move, history, deletion and exact restoration");
  }
  if (await digest() !== wasmSha256) throw Error("Serving component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, route, wasmSha256, steps, observations }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, route, wasmSha256, steps, observations, error: String(error) }, null, 2));
  await ctx.shot("thermal-load-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
