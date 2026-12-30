import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFile,readdir,realpath,writeFile} from 'node:fs/promises';
import {join,dirname} from 'node:path';
import {makeFixture} from './ifc-earlier-private-label-fixture.ts';
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
export async function checkEarlierLogical({context,command,evaluate,until,set,click,origin,downloadEvents,downloads,pause,run}) {
 const results=[];
 for(const {edition,entity} of [{edition:'IFC4',entity:'30'},{edition:'IFC2X3',entity:'17'}]) {
  const before='IFCLOGICAL(.U.)',after='IFCLOGICAL(.T.)',source=Buffer.from('\ufeff'+(await makeFixture(edition)).replace("IFCLABEL('Reference A')",'/* retained */'+before).replace(/\r?\n/g,'\r\n')),expected=Buffer.from(source.toString().replace(before,after)),fixture=join(run,edition+'.ifc');await writeFile(fixture,source);
  await command('browsingContext.navigate',{context,url:origin,wait:'complete'});await until('!!document.querySelector("#file") && !document.querySelector("#language").disabled');await set('language','en');await until('document.querySelector("#file")?.getClientRects().length > 0 && !document.querySelector("#loader-status")?.textContent && typeof document.querySelector("#file")?.onchange === "function"');
  const target=await command('browsingContext.locateNodes',{context,locator:{type:'css',value:'#file'}});assert.equal(target.nodes.length,1);await command('input.setFiles',{context,element:{sharedId:target.nodes[0].sharedId},files:[fixture]});
  await until(`document.querySelector("#edition-title")?.textContent===${JSON.stringify(edition)} && !document.querySelector("#entity").disabled`);await set('entity',entity);await click('inspect-properties');await until('document.querySelector("#property-type")?.textContent==="IFCLOGICAL" && document.querySelector("#property-boolean")?.value==="U"');
  assert.equal(await evaluate('document.querySelector("#property-unknown").textContent'),'Unknown');await click('earlier-property-check');await until('!document.querySelector("#property-apply").disabled');await set('property-boolean','T');await set('language','de');await until('document.querySelector("#property-unknown").textContent==="Unbekannt"');assert.equal(await evaluate('document.querySelector("#property-boolean").value'),'T');await set('language','en');await click('property-apply');await until('!document.querySelector("#undo").disabled');
  const start=downloadEvents.length, prior=new Set(await readdir(downloads));await click('export');let completed;
  for(let n=0;n<150&&!completed;n++){const events=downloadEvents.slice(start),began=events.find(e=>e.method==='browsingContext.downloadWillBegin'&&e.params.context===context);if(began)completed=events.find(e=>e.method==='browsingContext.downloadEnd'&&e.params.context===context&&e.params.download===began.params.download);if(!completed)await pause(100);}
  assert.equal(completed?.params.status,'complete');const names=(await readdir(downloads)).filter(n=>n.endsWith('.ifc')&&!prior.has(n));assert.equal(names.length,1);const output=join(downloads,names[0]);assert.equal(dirname(await realpath(output)),await realpath(downloads));if(completed.params.filepath)assert.equal(await realpath(completed.params.filepath),await realpath(output));assert.deepEqual(await readFile(output),expected);assert.deepEqual(await readFile(fixture),source);
  results.push({edition,sourceSha256:sha(source),exportSha256:sha(expected),unknown:['Unknown','Unbekannt'],preservedPending:'T',exactBytes:true});
 }
 return results;
}
