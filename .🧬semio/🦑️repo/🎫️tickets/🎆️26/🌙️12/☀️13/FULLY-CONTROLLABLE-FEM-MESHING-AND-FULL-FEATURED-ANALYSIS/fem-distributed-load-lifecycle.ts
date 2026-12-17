import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
import { verifyLoadOwner } from "./fem-load-browser-lifecycle";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and a developer origin");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1") throw Error("Use a local developer origin");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { activateGuestTrace, writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const out = join(import.meta.dir, "🗑️generated", "distributed-load-" + dimension + "-" + url.port);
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
const fixture = JSON.parse(readFileSync(join(import.meta.dir, "fem-distributed-load-lifecycle.json"), "utf8"));
const model = fixture[dimension];
const entries = Object.entries(model.fields) as [string, [string, number, number]][];
const steps: string[] = [];
let commandObservation = "";
let commandAlerts: string[] = [];
const allLoads = new RegExp("^" + model.row + " ");
const rowAt = (ordinal: number) => new RegExp("^" + model.row + " .* @ " + model.target + " #" + ordinal + "(?:\\s|$)");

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
async function rowIds(): Promise<string[]> {
  return ctx.artTree().getByText(allLoads).evaluateAll(elements => [...new Set(elements.map(element => element.closest('[role="treeitem"]')?.id).filter(Boolean))]);
}
async function field(key: string, label: string) {
  const found = await ctx.field(label, ["load." + key]);
  if (!found) throw Error("Missing Inspector field " + key);
  return found;
}
async function verifyValues(id: string, edited: boolean) {
  let actual;
  const ready = await ctx.until(async () => {
    if ((await ctx.selection()).id !== id) return false;
    actual = await Promise.all(entries.map(async ([key, [label]]) => (await ctx.readField(await field(key, label))).trim()));
    return entries.every(([, [, before, after]], index) => actual[index] !== "" && Number(actual[index]) === (edited ? after : before));
  }, 15_000, 120);
  if (ready < 0) throw Error("Incorrect traction vector " + JSON.stringify(actual));
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.ensureInsp();
}

try {
  await ctx.init();
  if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(ctx.page);
  await ctx.boot(90_000);
  await ctx.workbench();
  await openCases();
  const original = new Set(await rowIds());
  const args = { [model.targetArgument]: model.target, [model.ordinal]: model.start, caseId: fixture.caseId, ...Object.fromEntries(entries.map(([key, [, initial]]) => [key, initial])) };
  ctx.verbKinds = new Map([[model.command, "command"]]);
  const result = await ctx.runAction(model.command, args, { win: "model" });
  commandObservation = result.observed;
  commandAlerts = await ctx.alerts();
  if (!result.pass || !result.observed.includes("via command")) throw Error(result.observed);
  await openCases();
  await ctx.findRow(rowAt(model.start));
  let created: string[] = [];
  if (await ctx.until(async () => (created = (await rowIds()).filter(domId => !original.has(domId))).length === 1, 20_000, 120) < 0) throw Error("Expected one new distributed load, saw " + JSON.stringify(created));
  await ctx.page.locator("[id=" + JSON.stringify(created[0]) + "]").click();
  let id = "";
  if (await ctx.until(async () => {
    id = (await ctx.selection()).id ?? "";
    return !!id && created[0].endsWith(Buffer.byteLength(id, "utf8") + ":" + id);
  }, 12_000, 120) < 0) throw Error("Created load did not select");
  await verifyLoadOwner(ctx, rowAt(model.start), fixture.caseName, id);
  await verifyValues(id, false);
  steps.push("created an exact distributed load through Command");
  for (const [key, [label, , edited]] of entries) {
    const control = await field(key, label);
    await ctx.setField(control, edited);
    if (await ctx.until(async () => Number(await ctx.readField(await field(key, label))) === edited, 12_000, 120) < 0) throw Error("Inspector edit did not commit for " + key);
  }
  await verifyValues(id, true);
  const ordinal = await field(model.ordinal, model.ordinal === "edge" ? "Edge" : "Face");
  const target = await ctx.chooseOption(ordinal.loc, model.retarget);
  if (!target.ok) throw Error("Could not retarget " + JSON.stringify(target.options));
  await verifyLoadOwner(ctx, rowAt(model.retarget), fixture.caseName, id);
  const owner = await ctx.chooseOption((await field("case", "Load Case")).loc, new RegExp("^" + fixture.newCase + "$"));
  if (!owner.ok) throw Error("Could not move load to " + fixture.newCase);
  await verifyLoadOwner(ctx, rowAt(model.retarget), fixture.newCase, id);
  await verifyValues(id, true);
  steps.push("edited every traction component, retargeted the load and moved its case");
  await history("Undo");
  await verifyLoadOwner(ctx, rowAt(model.retarget), fixture.caseName, id);
  await history("Redo");
  await verifyLoadOwner(ctx, rowAt(model.retarget), fixture.newCase, id);
  await ctx.inspTree().getByRole("button", { name: "Delete", exact: true }).last().click();
  await openCases();
  const suffix = Buffer.byteLength(id, "utf8") + ":" + id;
  if (await ctx.until(async () => !(await rowIds()).some(domId => domId.endsWith(suffix)), 15_000, 120) < 0) throw Error("The authored load remained after deletion");
  await history("Undo");
  await verifyLoadOwner(ctx, rowAt(model.retarget), fixture.newCase, id);
  await verifyValues(id, true);
  steps.push("verified move history and restored the exact deleted load");
  if (await digest() !== wasmSha256) throw Error("Serving component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, wasmSha256, steps }, null, 2));
  console.log("PASS " + dimension + " " + steps.join(" · "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, wasmSha256, steps, commandObservation, commandAlerts, error: String(error) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("distributed-load-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
