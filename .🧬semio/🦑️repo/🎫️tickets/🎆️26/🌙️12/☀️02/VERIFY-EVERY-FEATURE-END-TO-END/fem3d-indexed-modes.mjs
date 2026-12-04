import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const dimension = process.env.FEM_INDEXED_MODES_DIM ?? "3d";
assert.ok(["2d", "3d"].includes(dimension));
const url = process.env.FEM_INDEXED_MODES_URL ?? `http://127.0.0.1:${dimension === "2d" ? 6284 : 6285}/?plugin=fem${dimension}&role=editor`;
const origin = new URL(url);
assert.equal(origin.hostname, "127.0.0.1");
assert.equal(origin.searchParams.get("plugin"), `fem${dimension}`);
const bucklingOnly = process.argv.includes("--buckling-only");
const tag = process.env.FEM_INDEXED_MODES_TAG ?? `fem${dimension}-indexed-modes`;
assert.match(tag, /^[a-z0-9-]+$/u);
const out = fileURLToPath(new URL(`./🗑️generated/${tag}${bucklingOnly ? "-buckling" : ""}/`, import.meta.url));
const expectedHash = process.env.FEM_INDEXED_MODES_CORE_SHA256 ?? "67f1fca526aa534ac0fa44fb04bb2a14e68113793d5214776f703d8f2eae1128";
const expectedBytes = Number(process.env.FEM_INDEXED_MODES_CORE_BYTES ?? 179166887);
assert.match(expectedHash, /^[a-f0-9]{64}$/u);
assert.ok(Number.isSafeInteger(expectedBytes) && expectedBytes > 0);
const evidence = { url, checks: [] };
await mkdir(out, { recursive: true });
async function core() {
  const response = await fetch(new URL("/🔌️plugin-modules/🏗️fem/semio_hub_fem_component.core.wasm", origin), { signal: AbortSignal.timeout(60000) });
  const hash = new Bun.CryptoHasher("sha256");
  let bytes = 0;
  for await (const chunk of response.body) { bytes += chunk.length; hash.update(chunk); }
  const result = { status: response.status, bytes, sha256: hash.digest("hex") };
  assert.deepEqual(result, { status: 200, bytes: expectedBytes, sha256: expectedHash });
  return result;
}
async function record(id, fn) {
  const row = { id };
  evidence.checks.push(row);
  try { Object.assign(row, await fn()); } catch (error) { row.pass = false; row.error = String(error); }
  console.log(JSON.stringify(row));
}
evidence.before = await core();
console.log("core before", JSON.stringify(evidence.before));
const browser = await chromium.launch();
const x = new Ctx({ ...APPS[dimension], url }, browser, { out, shots: out });
async function control(label, key) {
  await x.panel("Results", true);
  for (const role of ["spinbutton", "textbox", "slider", "combobox"]) {
    const loc = x.page.getByRole(role, { name: label, exact: true }).first();
    if (await loc.count()) return { loc, role, label };
  }
  const loc = x.page.locator(`[id$="-play-results.${key}.control"]`).first();
  assert.ok(await loc.count(), `${label} missing`);
  return { loc, role: "spinbutton", label };
}
async function set(label, key, value) {
  const c = await control(label, key);
  await x.setField(c, value);
  await x.page.waitForTimeout(1500);
  return x.readField(await control(label, key));
}
async function mode(name) {
  const c = await control("Mode", "mode");
  const result = await x.chooseOption(c.loc, new RegExp(`^${name}$`, "i"));
  assert.ok(result.ok, `${name} unavailable: ${result.options}`);
  await x.page.waitForTimeout(1200);
}
function numericModeCaption(kind, index) {
  return kind === "Modal" ? new RegExp(`^Mode ${index}: (-?\\d+(?:\\.\\d+)?) Hz\\b`) : new RegExp(`^Buckling mode ${index}: (?:Factor )?(-?\\d+(?:\\.\\d+)?)\\b`);
}
async function indexed(kind, index) {
  const readback = await set("Mode Index", "mode-index", index);
  const prefix = kind === "Modal" ? `Mode ${index}:` : `Buckling mode ${index}:`;
  const expression = numericModeCaption(kind, index);
  const ms = await x.until(async () => expression.test(await x.caption()), 60000, 500);
  const caption = await x.caption();
  const match = expression.exec(caption);
  return { pass: ms >= 0 && Number(readback) === index && !!match && Number.isFinite(Number(match[1])), readback, caption, elapsed: ms, prefix };
}
async function documentCount(kind, count) {
  const summary = await x.toSummary();
  const expression = new RegExp(kind + " Count\\s*(?:\\|\\s*)?" + count + "\\b", "i");
  const landed = summary ? await x.until(async () => expression.test(await x.insp()), 30000, 500) : -1;
  const text = await x.insp();
  return { summary, landed, excerpt: text.split("\n").filter((line, i, lines) => /(?:Modal|Buckling) Count/i.test(line) || (i > 0 && /(?:Modal|Buckling) Count/i.test(lines[i - 1]))).join(" | ") };
}
async function authorCount(kind, key, count) {
  const value = await set(kind + " Count", key, count);
  const document = await documentCount(kind, count);
  const readback = await x.readField(await control(kind + " Count", key));
  return { value, readback, document, pass: Number(value) === count && Number(readback) === count && document.landed >= 0 };
}
async function reduce(kind, key, count) {
  const value = await set(kind + " Count", key, count);
  const document = await documentCount(kind, count);
  const readback = await x.readField(await control(kind + " Count", key));
  const expression = numericModeCaption(kind, count);
  const settled = await x.until(async () => expression.test(await x.caption()), 60000, 500);
  const index = Number(await x.readField(await control("Mode Index", "mode-index")));
  const caption = await x.caption();
  return { value, readback, document, index, caption, settled, pass: Number(value) === count && Number(readback) === count && document.landed >= 0 && index === count && settled >= 0 && expression.test(caption) };
}
try {
  await x.init();
  evidence.boot = await x.boot(180000);
  await x.panel("Results", true);
  const mark = x.mark();
  if (!bucklingOnly) {
  await record("modal-count-4", () => authorCount("Modal", "modal-count", 4));
  await mode("Modal");
  for (const index of [1, 2, 3, 4]) await record(`modal-${index}`, () => indexed("Modal", index));
  await record("modal-count-reduction", () => reduce("Modal", "modal-count", 2));
  }
  await record("buckling-count-2", () => authorCount("Buckling", "buckling-count", 2));
  await mode("Buckling");
  for (const index of [1, 2]) await record(`buckling-${index}`, () => indexed("Buckling", index));
  if (!bucklingOnly) await record("buckling-count-reduction", () => reduce("Buckling", "buckling-count", 1));
  evidence.console = x.consoleSince(mark);
} catch (error) { evidence.error = String(error); console.error(error); }
finally {
  await browser.close();
  try { evidence.after = await core(); console.log("core after", JSON.stringify(evidence.after)); } catch (error) { evidence.hashError = String(error); }
  await writeFile(out + "/evidence.json", JSON.stringify(evidence, null, 2));
}
if (evidence.error || evidence.hashError || evidence.console?.fatal || evidence.checks.some(row => row.pass === false)) process.exitCode = 1;
