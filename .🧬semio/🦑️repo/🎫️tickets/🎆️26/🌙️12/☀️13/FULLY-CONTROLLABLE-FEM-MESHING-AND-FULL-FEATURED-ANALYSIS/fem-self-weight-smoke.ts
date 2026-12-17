import { mkdirSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";
const [dimension, address] = process.argv.slice(2);
if (!address || !["2d", "3d"].includes(dimension)) throw Error("Pass dimension and origin");
const url = new URL(address);
if (url.hostname !== "127.0.0.1" || url.protocol !== "http:") throw Error("Use local origin");
const receipt = new URL(["🔌️plugin-modules", "🏗️fem", "🧾️receipt.json"].map(encodeURIComponent).join("/"), url);
async function digest() { const r = await fetch(receipt); const v = await r.json(); if (!r.ok || !/^[0-9a-f]{64}$/.test(v.wasmSha256)) throw Error("Missing receipt"); return v.wasmSha256; }
const sha = await digest(); if (process.env.FEM_EXPECTED_DIGEST !== sha) throw Error("Unexpected receipt");
const root = resolve(import.meta.dir, "../../../../../../..");
const matrix = join(root, ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs")); const { Ctx } = await import(join(matrix, "lib.mjs"));
const out = join(import.meta.dir, "🗑️generated", `self-weight-${dimension}-${url.port}`); mkdirSync(out, { recursive: true });
const browser = await chromium.launch(); const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const steps=[];
try {
 await ctx.init(); await ctx.boot(90000); await ctx.workbench();
 const select = async () => { const selected=await ctx.selectRow(/^dead(?:\s|$)/i,{group:"Load Cases"}); if(!selected.ok) throw Error(selected.why ?? "Could not select load case"); };
 await select(); const id=(await ctx.selection()).id; if (!id) throw Error("Load case identity unavailable");
 const field=async()=>{const f=await ctx.field("Self Weight",["load-case.self-weight"]); if(!f) throw Error("Self Weight control missing"); return f;};
 const original=await ctx.readField(await field()); if (!['true','false'].includes(original)) throw Error(`Invalid initial state ${original}`);
 await ctx.setField(await field(),original!=="true");
 if(await ctx.until(async()=>await ctx.readField(await field())!==original,20000,100)<0) throw Error("Self Weight did not change");
 const changed=await ctx.readField(await field()); await ctx.toSummary(); await select();
 if ((await ctx.selection()).id!==id || await ctx.readField(await field())!==changed) throw Error("Edit did not persist for the same load case");
 await ctx.panel("History",true); await ctx.historyPanel().getByRole("button",{name:"Undo",exact:true}).first().click();
 await ctx.toSummary(); await select();
 if(await ctx.until(async()=>await ctx.readField(await field())===original,20000,100)<0) throw Error("Undo did not restore Self Weight");
 if((await ctx.selection()).id!==id) throw Error("Undo changed load case identity");
 if(await digest()!==sha) throw Error("Receipt changed");
 steps.push({id,original,changed,undo:original}); writeFileSync(join(out,"report.json"),JSON.stringify({ok:true,sha,steps},null,2)); console.log(`PASS ${dimension} load case Self Weight edit and undo`);
} catch(error) { writeFileSync(join(out,"report.json"),JSON.stringify({ok:false,sha,steps,error:String(error),console:ctx.consoleSince(0)},null,2)); await ctx.shot("self-weight-failure").catch(()=>{}); throw error; } finally { await browser.close(); }
