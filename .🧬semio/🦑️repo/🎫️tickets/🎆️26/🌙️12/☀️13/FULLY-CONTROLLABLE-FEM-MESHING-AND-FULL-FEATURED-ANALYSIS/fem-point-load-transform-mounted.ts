import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const [dimension, address] = process.argv.slice(2);
const expected = { x: 21, y: 21, z: 1, fx: 137, fy: -251, fz: 83 };
const shifted = { ...expected, x: expected.x + 2, y: expected.y + 3 };
if (dimension === "--self-test") {
  if (shifted.x !== 23 || shifted.y !== 24 || shifted.fx !== expected.fx || shifted.fy !== expected.fy || shifted.fz !== expected.fz) throw Error("fixture oracle failed");
  console.log("PASS point-load transform fixture oracle");
  process.exit(0);
}
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass 2d or 3d and an isolated candidate URL");
const url = new URL(address);
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port || ["6086","6087","6088","6089","6097","6098","6106","6107","6108"].includes(url.port)) throw Error("Use an isolated local candidate");
const expectedDigest = process.env.FEM_EXPECTED_DIGEST;
if (!expectedDigest || !/^[0-9a-f]{64}$/.test(expectedDigest)) throw Error("FEM_EXPECTED_DIGEST must identify the candidate component");
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() {
  const response = await fetch(receipt);
  const data = await response.json() as { wasmSha256?: string };
  if (!response.ok || data.wasmSha256 !== expectedDigest) throw Error("The serving component does not match FEM_EXPECTED_DIGEST");
  return data.wasmSha256;
}
const wasmSha256 = await digest();
const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(ticket, "🗑️generated", `point-load-transform-${dimension}-${url.port}`);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const name = `Point movement ${Date.now()}`;
const caseName = `Independent load case ${Date.now()}`;
const hostGroup = dimension === "2d" ? "Regions" : "Solids";
const hostArgument = dimension === "2d" ? "regionId" : "solidId";
const observations: unknown[] = [];
let loadId = "", hostId = "", caseId = "", caseValue = "";
const escape = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
async function action(id: string, args: Record<string, unknown>, post: () => Promise<boolean>) {
  const result = await ctx.runAction(id, args, { win: "model", timeout: 90_000, verify: { post } });
  observations.push({ action: id, observed: result.observed });
  if (!result.pass || /arg .* missing|no value|option .* not in|fill .*:/.test(result.observed)) throw Error(`${id}: ${result.observed}`);
}
async function select(re: RegExp, group: string) {
  const result = await ctx.selectRow(re, { group });
  if (!result.ok || !result.sel?.id) throw Error(result.why ?? `Cannot select ${re}`);
  return result.sel.id as string;
}
async function openLoads() { await ctx.panel("Artifact", true); await ctx.expandGroup("Load Cases"); await ctx.openCases(); }
const hostRow = new RegExp(escape(name));
const caseRow = new RegExp(escape(caseName));
const loadRow = () => new RegExp(`Point.*in ${escape(hostId)}`);
async function readLoad() {
  await openLoads();
  const selected = await select(loadRow(), "Load Cases");
  if (loadId && selected !== loadId) throw Error("The point load identity changed");
  loadId ||= selected;
  const fields: Record<string, number | string> = {};
  for (const key of dimension === "2d" ? ["x", "y", "fx", "fy"] : ["x", "y", "z", "fx", "fy", "fz"]) {
    const field = await ctx.field(`__load_${key}__`, [`load.${key}`]);
    if (!field) throw Error(`Missing load.${key} inspector field`);
    fields[key] = Number((await ctx.readField(field)).replace("−", "-"));
  }
  for (const [key, token] of [["case", "load.case"], ["host", dimension === "2d" ? "load.region" : "load.solid"]]) {
    const field = await ctx.field(`__load_${key}__`, [token]);
    if (!field) throw Error(`Missing ${token} inspector field`);
    fields[key] = await ctx.readField(field);
  }
  return fields;
}
function matches(fields: Record<string, number | string>, want: typeof expected) {
  const keys = dimension === "2d" ? ["x", "y", "fx", "fy"] : ["x", "y", "z", "fx", "fy", "fz"];
  return keys.every(key => Math.abs(Number(fields[key]) - want[key as keyof typeof expected]) < 1e-8) && fields.case === caseValue;
}
async function history(action: "Undo" | "Redo") {
  await ctx.panel("History", true);
  await ctx.historyPanel().getByRole("button", { name: action, exact: true }).first().click();
  await ctx.panel("History", false);
  await ctx.panel("Artifact", true);
}
try {
  await ctx.init(); await ctx.boot(90_000); await ctx.panel("Artifact", true);
  const materialId = await ctx.refId("Materials");
  if (!materialId) throw Error("No fixture material available");
  await action("addLoadCase", { name: caseName, selfWeight: false }, async () => { await ctx.expandGroup("Load Cases"); return (await ctx.rowLoc(caseRow).count()) > 0; });
  caseId = await select(caseRow, "Load Cases");
  const geometry = dimension === "2d" ? { name, x: 20, y: 20, width: 4, height: 4, materialId, thickness: 0.2, meshSize: 1 } : { name, x: 20, y: 20, width: 4, depth: 4, height: 2, baseZ: 0, layers: 1, materialId, meshSize: 1 };
  await action(dimension === "2d" ? "addRegion" : "addSolid", geometry, async () => { await ctx.expandGroup(hostGroup); return (await ctx.rowLoc(hostRow).count()) > 0; });
  hostId = await select(hostRow, hostGroup);
  const point = dimension === "2d" ? { [hostArgument]: hostId, caseId, x: expected.x, y: expected.y, fx: expected.fx, fy: expected.fy } : { [hostArgument]: hostId, caseId, ...expected };
  await action("addPointLoad", point, async () => { await openLoads(); return (await ctx.rowLoc(loadRow()).count()) > 0; });
  const before = await readLoad();
  caseValue = String(before.case);
  if (!caseValue.includes(caseName) && !caseValue.includes(caseId)) throw Error("The point load is not in the authored load case");
  if (!matches(before, expected)) throw Error(`Unexpected authored load ${JSON.stringify(before)}`);
  const hostValue = before.host;
  await select(hostRow, hostGroup);
  const translation = dimension === "2d" ? { dx: 2, dy: 3 } : { dx: 2, dy: 3, dz: 0 };
  await action("translateSelection", translation, async () => { const current = await readLoad().catch(() => null); return !!current && matches(current, shifted) && current.host === hostValue; });
  const moved = await readLoad();
  await history("Undo");
  if (await ctx.until(async () => { const current = await readLoad().catch(() => null); return !!current && matches(current, expected) && current.host === hostValue; }, 30_000, 150) < 0) throw Error("Undo did not restore the point and its case");
  const undone = await readLoad();
  await history("Redo");
  if (await ctx.until(async () => { const current = await readLoad().catch(() => null); return !!current && matches(current, shifted) && current.host === hostValue; }, 30_000, 150) < 0) throw Error("Redo did not restore the transformed point and its case");
  const redone = await readLoad();
  await digest();
  const report = { ok: true, dimension, wasmSha256, hostId, caseId, loadId, before, moved, undone, redone, observations };
  writeFileSync(join(out, "report.json"), JSON.stringify(report, null, 2));
  console.log(`PASS ${dimension} attached point follows one transform, undo and redo`);
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, dimension, wasmSha256, hostId, caseId, loadId, observations, error: String(error), console: ctx.consoleSince(0) }, null, 2));
  await ctx.shot("point-load-transform-failure").catch(() => {});
  throw error;
} finally { await browser.close(); }
