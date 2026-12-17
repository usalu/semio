import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const target=join(import.meta.dir,"v3-config-page-observe-browser.ts");
let source=await readFile(target,"utf8");
const once=(text:string,find:string,replacement:string)=>{assert.equal(text.split(find).length,2,"anchor changed");return text.replace(find,replacement)};
const importNeedle="import { publishOperationFault, typedOperationAcknowledgements, withTypedOperationCall }";
const importReplacement="import { publishOperationFault, typedOperationAcknowledgements, withTypedOperationCall, typedOperationResult }";
const turnNeedle="results.push(turn);";
const capture=turnNeedle+`\nfor (const effect of turn.effects) { const page = typedOperationResult(effect); if (page) { const rows=(globalThis.__v3ActorTurnPages ??= []); if (rows.length<128) rows.push({actorId,activationGeneration:String(activation.activationGeneration),instanceId,command:inspected.actionId,receiver:page.token.receiver,operation:String(page.token.operation),generation:String(page.token.generation),sequence:page.token.sequence,attempt:page.token.attempt,lane:page.lane}); } }`;
const actorRoute=`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts"),async route=>{
    try {
      const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
      const response=await route.fetch({headers});assert.equal(response.status(),200);let code=await response.text();
      const a=${JSON.stringify(importNeedle)},b=${JSON.stringify(importReplacement)},c=${JSON.stringify(turnNeedle)},d=atob(${JSON.stringify(Buffer.from(capture).toString("base64"))});
      assert.equal(code.split(a).length,2,"actor drive import changed");assert.equal(code.split(c).length,2,"actor drive accept changed");
      code=code.replace(a,b).replace(c,d);await route.fulfill({response,body:code});
    } catch(error) {await route.abort();throw error;}
  });
`;
const embedded=Buffer.from(actorRoute).toString("base64");
source=once(source,'harness=once(harness,pageAnchor,route+pageAnchor);','harness=once(harness,pageAnchor,atob('+JSON.stringify(embedded)+')+route+pageAnchor);');
source=once(source,'const capture=retainNeedle+', 'const capture=retainNeedle+');
source=once(source,'actorId,receiver:page.token.receiver','actorId,activationGeneration:activation?.activationGeneration===undefined?null:String(activation.activationGeneration),receiver:page.token.receiver');
const old='console.log("[V3 CONFIG PAGE OBSERVATION]",JSON.stringify(pages.filter(row=>row.receiver===observed.instanceId&&row.operation===observed.operation)));';
const replacement=old+'console.log("[V3 ACTOR TURN PAGES]",JSON.stringify(await page.evaluate(()=>(globalThis.__v3ActorTurnPages??[]))));console.log("[V3 ACTUAL ADMISSIONS]",JSON.stringify(await page.evaluate(()=>(globalThis.__v3Admissions??[]))));';
source=once(source,old,replacement);
new Bun.Transpiler({loader:"ts"}).transformSync(source);
if(process.argv.includes("--check"))console.log("[V3 ACTOR PAGE] derived observation syntax verified");
await plugin({name:"v3-actor-page-observe",setup(build){build.onLoad({filter:/v3-config-page-observe-browser[.]ts$/},async a=>({contents:source,loader:"ts",resolveDir:dirname(a.path)}));}});
await import(target);
