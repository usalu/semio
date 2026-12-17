import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const url = new URL(process.argv[2] ?? "");
if (url.protocol !== "http:" || url.hostname !== "127.0.0.1" || !url.port) throw Error("Pass a local 2D candidate URL");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const fixture = JSON.parse(readFileSync(join(root, "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🔣️region-thickness.json"), "utf8"));
const receiptUrl = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
const digest = async () => { const response = await fetch(receiptUrl); const body = await response.json(); if (!response.ok || !/^[0-9a-f]{64}$/.test(body.wasmSha256)) throw Error("Missing component receipt"); return body.wasmSha256; };
const wasmSha256 = await digest();
const out = join(import.meta.dir, "🗑️generated", "region-thickness-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS["2d"], url: url.href }, browser, { out, shots: join(out, "shots") });
const values = [];
try {
  await ctx.init();
  await ctx.boot(90_000);
  for (const value of fixture.valid) {
    const region = await ctx.selectRow(/^r1(?:\s|$)/, { group: "Regions" });
    if (!region.ok || region.sel?.id !== "r1") throw Error("Could not select region r1");
    const field = await ctx.field("Thickness", ["region.thickness"]);
    if (!field || field.role !== "spinbutton") throw Error("Region thickness is not an exact number input");
    await ctx.setField(field, value);
    if (await ctx.until(async () => Number(await ctx.readField(field)) === value, 30_000, 120) < 0) throw Error("Thickness did not update: " + value);
    const other = await ctx.selectRow(/^n1(?:\s|$)/, { group: "Nodes" });
    if (!other.ok) throw Error("Could not leave region inspection");
    const reopened = await ctx.selectRow(/^r1(?:\s|$)/, { group: "Regions" });
    if (!reopened.ok || reopened.sel?.id !== "r1") throw Error("Could not reopen region r1");
    const persisted = await ctx.field("Thickness", ["region.thickness"]);
    if (!persisted || Number(await ctx.readField(persisted)) !== value) throw Error("Thickness did not persist: " + value);
    values.push(value);
  }
  if (await digest() !== wasmSha256) throw Error("Component changed during verification");
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: true, wasmSha256, values }, null, 2));
  console.log("PASS region thickness " + values.join(", "));
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ ok: false, wasmSha256, values, error: String(error) }, null, 2));
  await ctx.shot("region-thickness-failure").catch(() => undefined);
  console.error(error);
  process.exitCode = 1;
} finally { await browser.close(); }
