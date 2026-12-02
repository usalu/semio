import assert from "node:assert/strict";
import {mkdirSync,writeFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {chromium} from "playwright";
import {APPS} from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import {writeGuestTrace} from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/guest-trace.mjs";
import {Ctx,esc} from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const tracing=process.env.FEM_GUEST_TRACE==="1",batch=process.argv.includes("--batch"),preview=!!process.env.FEM2D_URL,tag=process.env.FEM2D_TAG??(preview?"preview":"baseline");
const output=fileURLToPath(new URL(`./🗑️generated/fem-native-print-2d-solve-${tag}${batch?"-batch":""}${tracing?"-trace":""}/`,import.meta.url));mkdirSync(output,{recursive:true});
const app={...APPS["2d"],url:process.env.FEM2D_URL??APPS["2d"].url};
const browser=await chromium.launch(),ctx=new Ctx(app,browser,{out:output,shots:output});
try{
 await ctx.init();
 const showDiagnostic=message=>{const line=message.text();if(line.includes("[fem2d-retire]"))console.log(JSON.stringify({diagnostic:line,type:message.type()}));};
 ctx.page.on("console",showDiagnostic);
 ctx.page.on("worker",worker=>worker.on("console",showDiagnostic));
 if(tracing)await ctx.context.route(/bridge\.js(?:\?|$)/,async route=>{
  const response=await route.fetch(),body=await response.text();
  const marker='const entry = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: !0 } };';
  if(!body.includes(marker))throw Error("guest trace marker missing");
  const skip=process.env.FEM_TRACE_ALL==="1" ? `if (/clock/i.test(iface) || (/clock/i.test(name) || /^now/i.test(name))) return run.apply(target, args);` : `if (iface !== "jobs") return run.apply(target, args);`;
  await route.fulfill({response,body:body.replace(marker,`${skip}\n    ${marker}`)});
 });
 await ctx.boot(180000);
 const count=async()=>await ctx.groupCount("Supports"),baseline=await count(),ids=await ctx.entityIds("Supports");
 assert.ok(baseline>0);assert.equal(ids.length,baseline);console.log(JSON.stringify({initialCaption:await ctx.caption(),baseline,ids}));
 const sceneSamples=[],actions=[];
 const sampleScene=async(label)=>{if(!preview)return;const sample=await ctx.analyze(app.modelClip,"r<100 && g>100 && b>140");sceneSamples.push({label,coloredPixels:sample.n,colors:sample.colors});};
 await sampleScene("initial");
 const roster=async()=>{
  const rows=[];
  for(const id of ids){
   const selected=await ctx.selectRow(new RegExp(`^${esc(id)}(?:\\s|$)`),{group:"Supports"});assert.ok(selected.ok);assert.equal(selected.sel.id,id);
   const fields={};for(const name of ["Node","Tx","Ty","Rz"]){const field=await ctx.field(name,[`support.${name.toLowerCase()}`]);fields[name]=field?await ctx.readField(field):null;}
   rows.push({id,fields});
  }
  return rows;
 };
 const sourceControls=async()=>{await ctx.panel("Results",true);return ctx.page.locator("[role=combobox],select").evaluateAll(nodes=>nodes.map(node=>({id:node.id,label:node.getAttribute("aria-label"),text:(node.textContent??"").trim(),value:node.value??""})));};
 const beforeRoster=tracing?await roster():null,beforeSources=tracing?await sourceControls():null;if(tracing)console.log(JSON.stringify({beforeRoster,beforeSources}));
 if(batch){
  const row=await ctx.selectRow(new RegExp(`^${esc(ids[0])}(?:\\s|$)`),{group:"Supports"});assert.ok(row.ok);assert.equal(row.sel.id,ids[0]);
  for(const [index,id] of ids.slice(1).entries()){
   const target=await ctx.findRow(new RegExp(`^${esc(id)}(?:\\s|$)`));assert.ok(target);await target.click({modifiers:["Shift"]});
   assert.ok(await ctx.until(async()=>(await ctx.selection()).n===index+2,15000)>=0);
  }
  const removed=await ctx.runAction("removeSelection",{},{verify:{pre:count,post:async()=>await count()===0}});assert.ok(removed.pass,removed.observed);
  actions.push({action:"removeSelection",ids});await sampleScene("removed-all");console.log(JSON.stringify({deletedTogether:ids,remaining:await count(),caption:await ctx.caption()}));
 }else{
  for(const [index,id] of ids.entries()){
   const row=await ctx.selectRow(new RegExp(`^${esc(id)}(?:\\s|$)`),{group:"Supports"});assert.ok(row.ok);assert.equal(row.sel.id,id);
   await ctx.btn("Delete").last().click({timeout:10000});const remaining=baseline-index-1;
   assert.ok(await ctx.until(async()=>await count()===remaining,45000)>=0);actions.push({action:"deleteSupport",id});await sampleScene(`deleted-${id}`);console.log(JSON.stringify({deleted:id,remaining,caption:await ctx.caption()}));
  }
 }
 const errorLine=async()=>(await ctx.text()).split("\n").find(line=>/^\s*(?:Analysis error|Analysis failed|Diverged|Singular|Failed)\b/i.test(line));
 const elapsed=await ctx.until(async()=>{const line=await errorLine();return line&&(!/^\s*Failed\b/i.test(line)||/512\s*\/\s*512/.test(line));},90000,500),error=await errorLine();console.log(JSON.stringify({unsupportedCaption:await ctx.caption(),analysisError:error??null,terminalAfterMilliseconds:elapsed}));
 await ctx.shot("unsupported");
 for(let expected=batch?baseline:1;expected<=baseline;expected++){
  const undo=await ctx.runAction("undo",{},{verify:{pre:count,post:async()=>await count()===expected}});assert.ok(undo.pass,undo.observed);actions.push({action:"undo",remaining:expected});await sampleScene(`restored-${expected}`);
 }
 const recovered=await ctx.solved(120000);const raw=(await ctx.text()).split("\n").filter(line=>/Failed|Pending|Converged|Updating results|Residual|Previous Results/i.test(line));await ctx.shot("recovery");
 if(tracing){
  const afterRoster=await roster(),afterSources=await sourceControls();await ctx.panel("History",true);
  const history=(await ctx.text()).split("\n").filter(line=>/^(Undo|Redo|Delete support)/.test(line.trim()));
  writeFileSync(`${output}/rosters.json`,JSON.stringify({beforeRoster,afterRoster,beforeSources,afterSources,history,sceneSamples,actions},null,2));
  console.log(JSON.stringify({afterRoster,rosterEqual:JSON.stringify(beforeRoster)===JSON.stringify(afterRoster),beforeSources,afterSources,history,sceneSamples}));
  await writeGuestTrace(ctx.page,`${output}/guest-trace.json`);writeFileSync(`${output}/console.json`,JSON.stringify(ctx.logs));
 }
 console.log(JSON.stringify({restoredSupports:await count(),recoveredCaption:await ctx.caption(),rawStatus:raw,recoveredAfterMilliseconds:recovered,fatal:ctx.consoleSince(0).fatal}));
 assert.ok(recovered>=0,"restored model settles");assert.equal(await count(),baseline);assert.equal(ctx.consoleSince(0).fatal,0);
 if(elapsed<0)process.exitCode=2;
}finally{writeFileSync(`${output}/console-final.json`,JSON.stringify(ctx.logs));await browser.close();}
