import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import assert from "node:assert/strict";
const root=import.meta.dir,passive=join(root,"v3-late-cancel-observe-browser.ts");
let harness=await readFile(passive,"utf8");
const once=(text:string,find:string,replacement:string)=>{assert.equal(text.split(find).length,2,"anchor changed");return text.replace(find,replacement)};
const check='  assert.equal(observed.reply.kind,"false","No published-but-retained false was observed; null and normal success are not proof");';
harness=once(harness,check,'  const pages=await page.evaluate(()=>(globalThis.__v3ConfigPages??[]));console.log("[V3 CONFIG PAGE OBSERVATION]",JSON.stringify(pages.filter(row=>row.receiver===observed.instanceId&&row.operation===observed.operation)));');
const pageAnchor='  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"),async route=>{';
const importNeedle="import { consumeTypedOperationEffects, typedOperationAcknowledgements }";
const importReplacement="import { consumeTypedOperationEffects, typedOperationAcknowledgements, typedOperationResult }";
const retainNeedle="retainTurnPresence(result);";
const capture=retainNeedle+`\nfor (const effect of result.effects) { const page = typedOperationResult(effect); if (page?.lane === 1) { const records = (globalThis.__v3ConfigPages ??= []); if (records.length < 128) records.push({actorId,receiver:page.token.receiver,operation:String(page.token.operation),generation:String(page.token.generation),sequence:page.token.sequence,attempt:page.token.attempt,lane:page.lane,call:call?.label??null}); } }`;
const route=`
  await page.route(url=>decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts"),async route=>{
    try {
      const headers={...route.request().headers()};delete headers["if-none-match"];delete headers["if-modified-since"];
      const response=await route.fetch({headers});assert.equal(response.status(),200);let code=await response.text();
      const importNeedle=${JSON.stringify(importNeedle)},importReplacement=${JSON.stringify(importReplacement)},retainNeedle=${JSON.stringify(retainNeedle)},capture=${JSON.stringify(capture).replaceAll("\\","\\\\")};
      assert.equal(code.split(importNeedle).length,2,"served settle import changed");assert.equal(code.split(retainNeedle).length,2,"served settle observation changed");
      code=code.replace(importNeedle,importReplacement).replace(retainNeedle,capture);await route.fulfill({response,body:code});
    } catch(error) {await route.abort();throw error;}
  });
`;
harness=once(harness,pageAnchor,route+pageAnchor);
new Bun.Transpiler({loader:"ts"}).transformSync(harness);
if(process.argv.includes("--check"))console.log("[V3 CONFIG OBSERVE] derived probe syntax verified");
await plugin({name:"v3-config-observe",setup(build){build.onLoad({filter:/v3-late-cancel-observe-browser[.]ts$/},async a=>({contents:harness,loader:"ts",resolveDir:dirname(a.path)}));}});
await import(passive);
