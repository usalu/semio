/** 🤝️ Exercise the packaged browser library’s real same-origin viewer-to-writer handover. */
import assert from 'node:assert/strict';
import { packedReceiptDigestV1, servePackedSiteV1 } from "./wfc-packed-receipt.ts";
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import type {Page} from 'playwright';
import {ensureRepositoryBrowserPathV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts';
import {SITE_MANIFEST} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts';
import {clickCommandRow,fillStagedArgument,submitStagedVerb} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts';
import {twoTabProof,type Snapshot} from './grid2d-packed-two-tab-proof.ts';

const [folder,pin,engine='chromium',locale='en']=process.argv.slice(2);
assert.ok(folder,'Pass a packed candidate directory and exact receipt SHA-256');
assert.ok(pin && /^[a-f0-9]{64}$/u.test(pin),'Pass a 64-character receipt SHA-256');
assert.ok(engine==='chromium'||engine==='webkit','Expected chromium or webkit');
assert.ok(locale==='en'||locale==='de','Expected en or de');
const workspace=resolve(import.meta.dir,'../../../../../../..'),root=resolve(folder),output=join(import.meta.dir,'🗑️generated','grid2d-two-tab');
const receipt=await readFile(join(root,SITE_MANIFEST));
packedReceiptDigestV1(receipt, pin);
const candidate = JSON.parse(receipt.toString("utf8")) as { files: { path: string }[] };
assert.ok(candidate.files.some(row=>row.path==='grid2d/index.html'),'Candidate lacks the packed Grid2D route');
await mkdir(output,{recursive:true});
ensureRepositoryBrowserPathV1(workspace,process.env);
const {chromium,webkit}=await import('playwright');
const browser=await (engine==='chromium'?chromium:webkit).launch({headless:true});
const hosted = await servePackedSiteV1(root, pin).catch(async error=>{await browser.close();throw error});
const { origin } = hosted;
const timeout=120000,tile='two-tab-neutral',later='two-tab-after-handoff';

async function ready(page:Page){
  await page.waitForFunction(()=>document.querySelector('[data-shell-ready], [data-shell-error], [data-shell-not-found]'),null,{timeout});
  assert.equal(await page.locator('[data-shell-error], [data-shell-not-found]').count(),0,'The package could not open this document or viewer');
  assert.ok(await page.locator('[data-shell-ready]').count(),'Packaged shell did not become ready');
  assert.equal(await page.locator('#semio-site').evaluate(node=>JSON.parse(node.textContent??'{}').current),'grid2d');
}
async function closePanels(page:Page){
  const ids=await page.locator('[data-slot="panel"]:visible').evaluateAll(nodes=>nodes.map(node=>node.id.replace(/^framework\.panelTab\./u,'')));
  for(const id of ids) for(const button of await page.locator('[data-slot="panel-tab-button"]').all()) if(await button.getAttribute('id')===id&&await button.isVisible()){await button.click();break;}
}
async function command(page:Page,id:string,args:Record<string,string>){
  await closePanels(page); assert.equal(await clickCommandRow(page,id),'ok',`Public editor command ${id} is unavailable`);
  for(const [key,value] of Object.entries(args))assert.equal(await fillStagedArgument(page,key,value,'__unused__'),`${key}=${value}`,`Set ${id}.${key}`);
  assert.equal(await submitStagedVerb(page,id),'ok',`Submit ${id}`);
}
async function snapshot(page:Page):Promise<Snapshot>{
  await closePanels(page); assert.equal(await clickCommandRow(page,'exportMedia'),'ok','The editor must offer the public JSON export');
  assert.equal(await fillStagedArgument(page,'format','json','__unused__'),'format=json');
  const event=page.waitForEvent('download',{timeout}); assert.equal(await submitStagedVerb(page,'exportMedia'),'ok');
  const stream=await (await event).createReadStream(); assert.ok(stream,'JSON export stream missing');
  const chunks:Buffer[]=[]; for await(const chunk of stream)chunks.push(Buffer.from(chunk));
  const value=JSON.parse(Buffer.concat(chunks).toString('utf8')); assert.ok(Array.isArray(value.tiles)&&Array.isArray(value.pinned),'Invalid Grid2D snapshot export'); return value;
}
async function waitSnapshot(page:Page,accept:(value:Snapshot)=>boolean){
  const until=Date.now()+60000;do{const value=await snapshot(page);if(accept(value))return value;await page.waitForTimeout(500)}while(Date.now()<until);
  throw Error('Timed out waiting for the expected public snapshot');
}
async function role(page:Page,expected:'saved'|'browser-follower'){
  await page.locator(`[data-semio-save-state="${expected}"]`).waitFor({state:'visible',timeout});
}

try {
  const context=await browser.newContext({locale,viewport:{width:1280,height:800},deviceScaleFactor:1,acceptDownloads:true});
  context.setDefaultTimeout(timeout);context.setDefaultNavigationTimeout(timeout);
  const errors:string[]=[];
  const watch=(page:Page)=>{page.on('pageerror',error=>errors.push(error.message));page.on('requestfailed',request=>{if(!request.failure()?.errorText.includes('ERR_ABORTED'))errors.push(`request ${request.url()}: ${request.failure()?.errorText}`)});page.on('response',response=>{if(response.status()>=400)errors.push(`HTTP ${response.status()}: ${response.url()}`)});};
  try {
    const first=await context.newPage();watch(first);const address=new URL('/grid2d/',origin).href;
    assert.equal((await first.goto(address))?.status(),200);await ready(first);await role(first,'saved');
    const before=await snapshot(first);assert.ok(!before.tiles.some(row=>row.id===tile||row.id===later),'Probe tiles must be new');
    await command(first,'create-tile',{id:tile,weight:'1'});
    await waitSnapshot(first,s=>s.tiles.some(row=>row.id===tile));
    await command(first,'pin-cell',{x:'0',y:'0',tileId:tile});
    const edited=await waitSnapshot(first,s=>s.pinned.some(row=>row.x===0&&row.y===0&&row.tileId===tile));
    await role(first,'saved');
    const second=await context.newPage();watch(second);assert.equal((await second.goto(address))?.status(),200);await ready(second);
    await role(second,'browser-follower');
    const viewer=second.locator('canvas[data-surface-id="wfc.grid2d.surface.view-preview"], [data-surface-id="wfc.grid2d.surface.view-preview"] canvas, [data-surface-id="window:wfc-grid2d-view-preview"] canvas').first();
    await viewer.waitFor({state:'visible',timeout});
    await writeFile(join(output,`${engine}-${locale}-viewer.png`),await viewer.screenshot({timeout:5000}));
    const denied=await clickCommandRow(second,'create-tile'); assert.notEqual(denied,'ok','Viewer exposed the editor mutation command');
    await closePanels(second);
    const takeOver=second.locator('[data-semio-save-state="browser-follower"] button').first();
    await takeOver.waitFor({state:'visible',timeout});
    assert.match((await takeOver.innerText()).trim(),locale==='de'?/Hier bearbeiten/u:/Edit here/u,'Accessible public takeover is missing');
    await takeOver.focus();await takeOver.press('Enter');
    await role(second,'saved');await role(first,'browser-follower');
    const stale=await clickCommandRow(first,'create-tile'); assert.notEqual(stale,'ok','Former writer still exposes the mutation command');
    const reopened=await waitSnapshot(second,s=>isDeepStrictEqual(s,edited));
    assert.ok(twoTabProof({firstBefore:'editor',secondBefore:'viewer',firstAfter:'viewer',secondAfter:'editor',before,edited,reopened},tile),'Handover did not preserve the exact authored snapshot and exclusive roles');
    await command(second,'create-tile',{id:later,weight:'2'});
    const after=await waitSnapshot(second,s=>s.tiles.some(row=>row.id===later)); await role(second,'saved');
    assert.equal((await second.reload({waitUntil:'domcontentloaded'}))?.status(),200);await ready(second);await role(second,'saved');
    const afterReload=await waitSnapshot(second,s=>isDeepStrictEqual(s,after));
    assert.deepEqual(afterReload,after,'The new writer’s full snapshot did not survive reopen');
    await role(first,'browser-follower'); assert.deepEqual(errors,[],'Uncaught package browser or resource errors');
    const result={candidate:pin,engine,locale,viewer:'observed',viewerCommand:denied,handover:'public-control',exactSnapshot:true,writerEditAndReopen:true};
    await writeFile(join(output,`${engine}-${locale}-snapshots.json`),JSON.stringify({before,edited,reopened,after,afterReload},null,2));
    await writeFile(join(output,`${engine}-${locale}-result.json`),JSON.stringify(result,null,2));console.log(JSON.stringify(result));
  } finally {await context.close()}
} finally {try { await browser.close(); } finally { await hosted.close(); }}
