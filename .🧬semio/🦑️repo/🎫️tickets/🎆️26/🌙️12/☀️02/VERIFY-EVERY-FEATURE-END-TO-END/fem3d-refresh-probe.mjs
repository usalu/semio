import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";
import { writeGuestTrace } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";
import assert from "node:assert/strict";
const out=fileURLToPath(new URL("./🗑️generated/fem3d-refresh-traced",import.meta.url));
const browser=await chromium.launch();
const ctx=new Ctx(APPS["3d"],browser,{out,shots:out});
try {
 await ctx.init();
 await ctx.context.route(/bridge\.js(?:\?|$)/u,async route=>{
  const response=await route.fetch(),body=await response.text();
  const marker="const entry = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: !0 } };";
  assert.ok(body.includes(marker),"guest trace encoder");
  await route.fulfill({response,body:body.replace(marker,'if (side === "import" && name === "operationClockUs") return run.apply(target, args);\n'+marker)});
 });
 await ctx.boot(180000); await ctx.panel("Results",true);
 const scale=ctx.page.getByRole("spinbutton",{name:"Deformation Scale",exact:true}).first();
 const before=await ctx.caption(), old=Number(await scale.inputValue());
 await scale.fill(String(old===500?600:500)); await scale.press("Enter");
 await ctx.page.waitForTimeout(20000);
 const stale=await ctx.caption();
 await writeGuestTrace(ctx.page,`${out}/before-step.json`);
 const button=ctx.page.getByRole("button",{name:"Step +",exact:true}).first();
 const available=await button.count();
 if(available){await button.click(); await ctx.page.waitForTimeout(8000);}
 await writeGuestTrace(ctx.page,`${out}/after-step.json`);
 console.log(JSON.stringify({before,stale,available,after:await ctx.caption(),readback:Number(await scale.inputValue())}));
} finally { await browser.close(); }
