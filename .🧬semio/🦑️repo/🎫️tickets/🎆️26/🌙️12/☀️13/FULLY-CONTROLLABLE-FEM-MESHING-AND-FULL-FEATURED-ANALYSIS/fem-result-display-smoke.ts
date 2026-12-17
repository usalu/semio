import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const [dimension, address] = process.argv.slice(2);
if (!address || !["2d", "3d"].includes(dimension)) throw Error("Pass dimension and origin");
const url = new URL(address);
if (url.hostname !== "127.0.0.1" || url.protocol !== "http:") throw Error("Use local origin");
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() { const r = await fetch(receipt); const v = await r.json(); if (!r.ok || !/^[0-9a-f]{64}$/.test(v.wasmSha256)) throw Error("Missing receipt"); return v.wasmSha256; }
const sha = await digest();
if (process.env.FEM_EXPECTED_DIGEST !== sha) throw Error("Unexpected receipt");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", `result-display-${dimension}-${url.port}`); mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps = [];
try {
 await ctx.init(); await ctx.boot(90000); await ctx.panel("Results", true);
 const control = name => ctx.page.getByRole("combobox", { name, exact: true });
 const value = async name => (await control(name).textContent())?.trim();
 const change = async name => { const before = await value(name); const result = await ctx.chooseOption(control(name), undefined, { other: before }); if (!result.ok || result.picked === before) throw Error(`${name}: no alternative`); if (await ctx.until(async () => await value(name) === result.picked, 15000, 75) < 0) throw Error(`${name} did not publish ${result.picked}`); return result.picked; };
 const source = await change("Source");
 const mode = await change("Mode");
 if (await value("Source") !== source) throw Error("Mode changed Source");
 const contour = await change("Contour");
 if (await value("Source") !== source || await value("Mode") !== mode) throw Error("Contour changed another display field");
 await ctx.panel("Results", false); await ctx.panel("Results", true);
 if (await ctx.until(async () => await value("Source") === source && await value("Mode") === mode && await value("Contour") === contour, 15000, 75) < 0) throw Error("Display fields did not survive reopening");
 if (await digest() !== sha) throw Error("Receipt changed");
 steps.push({source,mode,contour}); writeFileSync(join(out,"report.json"),JSON.stringify({ok:true,sha,steps},null,2)); console.log(`PASS ${dimension} independent display edits survive reopening`);
} catch (error) { writeFileSync(join(out,"report.json"),JSON.stringify({ok:false,sha,steps,error:String(error),console:ctx.consoleSince(0)},null,2)); await ctx.shot("result-display-failure").catch(()=>{}); throw error; } finally { await browser.close(); }
