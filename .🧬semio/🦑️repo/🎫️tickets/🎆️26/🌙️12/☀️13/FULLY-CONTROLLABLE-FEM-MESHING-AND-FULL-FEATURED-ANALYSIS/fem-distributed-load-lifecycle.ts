import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { verifyLoadOwner } from "./fem-load-browser-lifecycle";

const [dimension, address, kind = "boundary", route = "command"] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
if (!["boundary", "member"].includes(kind) || !["command", "inspector"].includes(route) || (kind === "boundary" && route === "inspector")) throw Error("Choose boundary command, member command or member inspector");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { activateGuestTrace, writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const out = join(import.meta.dir, "🗑️generated", kind === "member" ? "member-load-" + dimension + "-" + url.port + "-" + route : "distributed-load-" + dimension + "-" + url.port);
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
const fixture = JSON.parse(readFileSync(join(import.meta.dir, kind === "member" ? "fem-member-load-lifecycle.json" : "fem-distributed-load-lifecycle.json"), "utf8"));
const model = fixture[dimension];
const entries = Object.entries(model.fields) as [string, [string, number, number]][];
const steps: string[] = [];
const observations: { stage: string; id: string; values: Record<string, number>; target: string; caseName: string }[] = [];
let commandObservation = "";
let commandAlerts: string[] = [];
const allLoads = new RegExp("^" + model.row + " ");
const rowAt = (target: string | number, edited = false) => {
  const first = kind === "member" ? String(entries[0][1][edited ? 2 : 1]).replace("-", "[-−]").replace(".", "\\.") : "";
  const location = kind === "member" ? target : model.target + " #" + target;
  return new RegExp("^" + model.row + " " + first + ".* @ " + location + "(?:\\s|$)");
};

async function openCases() {
  await ctx.panel("Artifact", true);
  await ctx.expandGroup("Load Cases");
  for (const name of [fixture.newCase, fixture.caseName]) {
    const row = await ctx.findRow(new RegExp("^" + name + "\\b"));
    if (!row) throw Error("Missing load case " + name);
    await row.scrollIntoViewIfNeeded();
    if (await row.getAttribute("aria-expanded") === "false") {
      await row.click();
      if (await ctx.until(async () => await row.getAttribute("aria-expanded") === "true", 5000, 100) < 0) throw Error("Could not expand load case " + name);
    }
  }
}
async function rowIds(label = allLoads): Promise<string[]> {
  return ctx.artTree().getByText(label).evaluateAll(elements => [...new Set(elements.map(element => element.closest('[role="treeitem"]')?.id).filter(Boolean))]);
}
async function field(key: string, label: string) {
  const found = await ctx.field(label, ["load." + key]);
  if (!found) throw Error("Missing Inspector field " + key);
  return found;
}
async function observe(stage: string, id: string, edited: boolean, target: string | number, caseName: string) {
  await verifyLoadOwner(ctx, rowAt(target, edited), caseName, id, { preserveSelection: true });
  let actual: string[] = [];
  let actualTarget = "";
  let actualCase = "";
  const ready = await ctx.until(async () => {
    if ((await ctx.selection()).id !== id) return false;
    actual = await Promise.all(entries.map(async ([key, [label]]) => (await ctx.readField(await field(key, label))).trim()));
    actualCase = (await ctx.readField(await field("case", "Load Case"))).trim();
    if (kind === "member") actualTarget = (await ctx.readField(await field("element", "Element"))).trim().split(/\s/)[0];
    return actualCase === caseName && (kind === "boundary" || actualTarget === target) && entries.every(([, [, before, after]], index) => actual[index] !== "" && Number(actual[index]) === (edited ? after : before));
  }, 15_000, 120);
  if (ready < 0) throw Error("Incorrect traction vector " + JSON.stringify(actual));
  observations.push({ stage, id, values: Object.fromEntries(entries.map(([key], index) => [key, Number(actual[index])])), target: kind === "member" ? actualTarget : String(target), caseName: actualCase });
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
}

async function createFromInspector() {
  const selected = await ctx.selectRow(new RegExp("^" + model.start + "(?:\\s|$)"), { group: "Elements" });
  if (!selected.ok || selected.sel?.id !== model.start) throw Error("Could not select the member " + model.start);
  const picker = ctx.inspTree().getByRole("treeitem", { name: model.picker, exact: true });
  if (await picker.getAttribute("aria-expanded") !== "true") await picker.click();
  await ctx.inspTree().locator('[id*=' + JSON.stringify(model.optionKey) + ']').getByText(fixture.caseName + " (" + fixture.caseId + ")", { exact: true }).click({ timeout: 10_000 });
  const dialog = ctx.page.getByRole("dialog").filter({ hasText: model.dialog });
  if (await ctx.until(() => dialog.isVisible(), 12_000, 120) < 0) {
    throw Error("The authored member dialog did not open: " + JSON.stringify({ dialogs: await ctx.page.getByRole("dialog").allTextContents(), alerts: await ctx.alerts() }));
  }
  for (const [key, [, initial]] of entries) {
    const name = "W" + key.slice(1) + " (N/m)";
    await dialog.getByRole("spinbutton", { name, exact: true }).fill(String(initial));
  }
  await dialog.getByRole("button", { name: "Add Load", exact: true }).click();
  await dialog.waitFor({ state: "hidden" });
}

try {
  await ctx.init();
  if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(ctx.page);
  await ctx.page.goto(url.href, { waitUntil: "domcontentloaded", timeout: 60_000 });
  await ctx.page.locator("[aria-label=" + JSON.stringify(APPS[dimension].viewLabel) + "]").first().waitFor({ timeout: 60_000 });
  await ctx.workbench();
  await openCases();
  const initialRow = rowAt(model.start);
  const original = new Set(await rowIds(initialRow));
  if (route === "inspector") await createFromInspector();
  else {
    const target = kind === "member" ? { elementId: model.start } : { [model.targetArgument]: model.target, [model.ordinal]: model.start };
    const args = { ...target, caseId: fixture.caseId, ...Object.fromEntries(entries.map(([key, [, initial]]) => [key, initial])) };
    ctx.verbKinds = new Map([[model.command, "command"]]);
    const result = await ctx.runAction(model.command, args, { win: "model" });
    commandObservation = result.observed;
    commandAlerts = await ctx.alerts();
    if (!result.pass || !result.observed.includes("via command")) throw Error(result.observed);
  }
  await openCases();
  await ctx.findRow(initialRow);
  let created: string[] = [];
  if (await ctx.until(async () => (created = (await rowIds(initialRow)).filter(domId => !original.has(domId))).length === 1, 20_000, 120) < 0) {
    throw Error("Expected one new distributed load, saw " + JSON.stringify(created) + " " + JSON.stringify(await ctx.alerts()));
  }
  await ctx.page.locator("[id=" + JSON.stringify(created[0]) + "]").click();
  let id = "";
  if (await ctx.until(async () => {
    id = (await ctx.selection()).id ?? "";
    return !!id && created[0].endsWith(Buffer.byteLength(id, "utf8") + ":" + id);
  }, 12_000, 120) < 0) throw Error("Created load did not select");
  await observe("created", id, false, model.start, fixture.caseName);
  steps.push("created an exact distributed load through " + route);
  for (const [key, [label, , edited]] of entries) {
    const control = await field(key, label);
    await ctx.setField(control, edited);
    if (await ctx.until(async () => Number(await ctx.readField(await field(key, label))) === edited, 12_000, 120) < 0) throw Error("Inspector edit did not commit for " + key);
  }
  await observe("edited", id, true, model.start, fixture.caseName);
  const targetField = kind === "member" ? await field("element", "Element") : await field(model.ordinal, model.ordinal === "edge" ? "Edge" : "Face");
  const target = await ctx.chooseOption(targetField.loc, kind === "member" ? new RegExp("^" + model.retarget + "(?:\\s|$)") : model.retarget);
  if (!target.ok) throw Error("Could not retarget " + JSON.stringify(target.options));
  await observe("retargeted", id, true, model.retarget, fixture.caseName);
  const owner = await ctx.chooseOption((await field("case", "Load Case")).loc, new RegExp("^" + fixture.newCase + "$"));
  if (!owner.ok) throw Error("Could not move load to " + fixture.newCase);
  await observe("moved", id, true, model.retarget, fixture.newCase);
  steps.push("edited every traction component, retargeted the load and moved its case");
  await history("Undo");
  await observe("undo", id, true, model.retarget, fixture.caseName);
  await history("Redo");
  await observe("redo", id, true, model.retarget, fixture.newCase);
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  await openCases();
  const suffix = Buffer.byteLength(id, "utf8") + ":" + id;
  if (await ctx.until(async () => !(await rowIds()).some(domId => domId.endsWith(suffix)), 15_000, 120) < 0) throw Error("The authored load remained after deletion");
  await history("Undo");
  await observe("restored", id, true, model.retarget, fixture.newCase);
  steps.push("verified move history and restored the exact deleted load");
  if (await digest() !== wasmSha256) throw Error("Serving component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, kind, route, wasmSha256, steps, observations }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  const browserErrors = ctx.logs.filter((entry) => ["error", "pageerror", "warning"].includes(entry.type)).slice(-30);
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, kind, route, wasmSha256, steps, observations, commandObservation, commandAlerts, browserErrors, error: String(error) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("distributed-load-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
