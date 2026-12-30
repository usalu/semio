/** 🖼️ Verify raster preparation on a pinned, integrity-checked packed Grid2D editor. */
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {join,resolve} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import sharp from 'sharp';
import type {Page, Locator} from 'playwright';
import {ensureRepositoryBrowserPathV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts';
import {serveStaticSite} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts';
import {readSitePromotionCandidateV1,SITE_MANIFEST} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts';
import {clickCommandRow,fillStagedArgument,submitStagedVerb} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts';
import {findRaster,type Fixture} from './grid2d-raster-pixel-match.ts';

const [folder,pin,engine='chromium']=process.argv.slice(2);
assert.ok(folder,'Pass the packed candidate directory and exact receipt SHA-256');
assert.ok(pin && /^[a-f0-9]{64}$/u.test(pin),'Pass the exact 64-character receipt SHA-256');
assert.ok(engine==='chromium'||engine==='webkit','Expected chromium or webkit');
const workspace=resolve(import.meta.dir,'../../../../../../..'), root=resolve(folder), output=join(import.meta.dir,'🗑️generated','grid2d-packed-raster');
const receipt=await readFile(join(root,SITE_MANIFEST));
assert.equal(createHash('sha256').update(receipt).digest('hex'),pin,'Packed receipt mismatch');
const candidate=await readSitePromotionCandidateV1(root,pin), paths=new Set(candidate.files.map(file=>file.path));
assert.ok(paths.has('grid2d/index.html'),'Candidate lacks the packaged Grid2D editor');
const viewerEntries=[...paths].filter(path=>/grid2d.*viewer.*index\.html$/iu.test(path));
const fixturePath=join(workspace,'✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster.json');
const fixture=JSON.parse(await readFile(fixturePath,'utf8')) as Fixture & {pixels:string};
assert.equal(fixture.width,9); assert.equal(fixture.height,9);
const raw=Buffer.from(fixture.rows.flatMap(row=>[...row].flatMap(index=>fixture.palette[Number(index)]!)));
assert.deepEqual(Buffer.from(fixture.pixels,'base64'),Buffer.from(fixture.rows.flatMap(row=>[...row].map(Number))));
const smallPng=await sharp(raw,{raw:{width:9,height:9,channels:4}}).png().toBuffer();
const largeRaw=Buffer.from(Array.from({length:64*64},(_,i)=>fixture.palette[(i%64+Math.floor(i/64))%4]!).flat());
const largePng=await sharp(largeRaw,{raw:{width:64,height:64,channels:4}}).png().toBuffer();
assert.ok(smallPng.length<=23*1024 && largePng.length<=23*1024,'Synthetic PNGs exceed the typed ingress limit');
await mkdir(output,{recursive:true});
ensureRepositoryBrowserPathV1(workspace,process.env);
const {chromium,webkit}=await import('playwright');
const browser=await (engine==='chromium'?chromium:webkit).launch({headless:true});
const {server,origin}=await serveStaticSite(root).catch(async error=>{await browser.close();throw error});
const timeout=120000, tile='raster-acceptance-tile';

async function closePanels(page:Page) {
  const ids=await page.locator('[data-slot="panel"]:visible').evaluateAll(nodes=>nodes.map(node=>node.id.replace(/^framework\.panelTab\./u,'')));
  for(const id of ids) for(const button of await page.locator('[data-slot="panel-tab-button"]').all()) if(await button.getAttribute('id')===id && await button.isVisible()){await button.click();break;}
}
async function command(page:Page,id:string,args:Record<string,string>) {
  await closePanels(page); const opened=await clickCommandRow(page,id);
  assert.equal(opened,'ok',`Public command ${id} is unavailable; typed ingress is missing`);
  for(const [key,value] of Object.entries(args)) assert.equal(await fillStagedArgument(page,key,value,'__unused__'),`${key}=${value}`,`Set ${id}.${key}`);
}
async function submit(page:Page,id:string){assert.equal(await submitStagedVerb(page,id),'ok',`Submit ${id}`)}
async function runCommand(page:Page,id:string,args:Record<string,string>){await command(page,id,args);await submit(page,id)}
async function snapshot(page:Page){
  await command(page,'exportMedia',{format:'json'}); const event=page.waitForEvent('download',{timeout}); await submit(page,'exportMedia');
  const stream=await (await event).createReadStream(); assert.ok(stream,'Expected actual JSON export');
  const chunks:Buffer[]=[]; for await(const chunk of stream) chunks.push(Buffer.from(chunk));
  return JSON.parse(Buffer.concat(chunks).toString('utf8')) as {tiles:{id:string;media:unknown}[];pinned:{x:number;y:number;tileId:string}[]};
}
async function waitSnapshot(page:Page,accept:(value:Awaited<ReturnType<typeof snapshot>>)=>boolean){
  const until=Date.now()+60000; do{const result=await snapshot(page);if(accept(result))return result;await page.waitForTimeout(500)}while(Date.now()<until);
  throw Error('Timed out waiting for exact authored Grid2D snapshot');
}
async function choosePng(page:Page,png:Buffer){
  await command(page,'chooseTilePng',{id:tile}); const event=page.waitForEvent('filechooser',{timeout:15000}); await submit(page,'chooseTilePng');
  const chooser=await event; assert.equal(chooser.isMultiple(),false);
  const accept=await chooser.element().getAttribute('accept'); assert.ok(accept?.includes('.png')&&accept.includes('image/png'),'Expected public PNG picker filter');
  await chooser.setFiles({name:'neutral.png',mimeType:'image/png',buffer:png});
}
async function activate(page:Page,prefix:string){
  await closePanels(page); const tab=page.locator(`[data-slot="mode-dock-tab"][data-window-id^="${prefix}"]`).first();
  await tab.waitFor({state:'visible',timeout}); if(await tab.getAttribute('data-active')!=='true')await tab.locator('[role="tab"]').click();
}
function canvas(page:Page,window:string,id:string):Locator {
  const target=`[data-surface-id="window:${window}"], [data-surface-id="${id}"]`;
  return page.locator(`canvas:is(${target}):visible, :is(${target}) canvas:visible`).first();
}
async function exactFrame(page:Page,window:string,id:string,name:string){
  await activate(page,window); const target=canvas(page,window,id); await target.waitFor({state:'visible',timeout});
  const until=Date.now()+60000, backgrounds=[[30,58,138],[127,29,29],[30,41,59]] as const;
  let last:Buffer|undefined;
  do {
    last=await target.screenshot({timeout:5000}); const image=await sharp(last).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    const match=findRaster(image.data,image.info.width,image.info.height,fixture,backgrounds);
    if(match){await writeFile(join(output,`${engine}-${name}.png`),last);console.log(JSON.stringify({stage:name,match}));return;}
    await page.waitForTimeout(400);
  } while(Date.now()<until);
  if(last)await writeFile(join(output,`${engine}-${name}-failure.png`),last);
  throw Error(`Exact 9×9 alpha-composited fixture not found in ${name}`);
}

try {
  for(const locale of ['en','de'] as const){
    const context=await browser.newContext({locale,viewport:{width:1280,height:800},deviceScaleFactor:1,acceptDownloads:true});
    context.setDefaultTimeout(timeout); context.setDefaultNavigationTimeout(timeout);
    const errors:string[]=[];
    try {
      const page=await context.newPage(); page.on('pageerror',error=>errors.push(error.message));
      page.on('requestfailed',request=>{if(!request.failure()?.errorText.includes('ERR_ABORTED'))errors.push(`request ${request.url()}: ${request.failure()?.errorText}`)});
      page.on('response',response=>{if(response.status()>=400)errors.push(`HTTP ${response.status()}: ${response.url()}`)});
      const address=new URL('/grid2d/',origin).href; assert.equal((await page.goto(address))?.status(),200);
      await page.waitForFunction(()=>document.querySelector('[data-shell-ready], [data-shell-error], [data-shell-not-found]'),null,{timeout});
      assert.equal(await page.locator('[data-shell-error], [data-shell-not-found]').count(),0);
      assert.ok(await page.locator('[data-shell-ready]').count(),'Packaged editor did not become ready');
      assert.equal(await page.locator('html').getAttribute('lang'),locale,'Requested locale did not reach the packaged shell');
      await page.locator('[data-semio-save-state="saved"]').waitFor({state:'visible',timeout});
      const before=await snapshot(page); assert.ok(!before.tiles.some(row=>row.id===tile),'Fixture tile must be new');
      await runCommand(page,'resize-grid',{width:'1',height:'1'});
      await runCommand(page,'create-tile',{id:tile,weight:'1'});
      await waitSnapshot(page,value=>value.tiles.some(row=>row.id===tile));
      await runCommand(page,'pin-cell',{x:'0',y:'0',tileId:tile});
      await waitSnapshot(page,value=>value.pinned.some(row=>row.x===0&&row.y===0&&row.tileId===tile));
      await activate(page,'wfc-grid2d-grid');
      const status=page.locator('[data-ui-node-key="wfc.grid2d.raster.status"]:visible').first();
      await status.waitFor({state:'hidden',timeout:60000});
      await choosePng(page,largePng); await status.waitFor({state:'visible',timeout:30000});
      assert.equal(await status.getAttribute('aria-live'),'polite','Preparation status must be an accessible live region');
      const control=page.locator('[data-ui-node-key="wfc.grid2d.raster.control"]:visible').first();
      assert.match((await control.innerText()).trim(),locale==='de'?/Abbrechen/u:/Cancel/u);
      await control.focus(); await control.press('Enter');
      await status.filter({hasText:locale==='de'?'Kachelvorschau angehalten':'Tile preview stopped'}).waitFor({timeout:30000});
      assert.match((await control.innerText()).trim(),locale==='de'?/Erneut versuchen/u:/Retry/u);
      await control.click();
      await status.filter({hasText:locale==='de'?'wird vorbereitet':'Preparing tile'}).waitFor({timeout:30000});
      await status.waitFor({state:'hidden',timeout});
      await waitSnapshot(page,value=>value.tiles.some(row=>row.id===tile && (row.media as {width?:number}).width===64));
      const expected={kind:'bitmap',width:9,height:9,palette:fixture.palette.map(([r,g,b,a])=>({r,g,b,a})),pixels:fixture.pixels};
      await choosePng(page,smallPng); await waitSnapshot(page,value=>isDeepStrictEqual(value.tiles.find(row=>row.id===tile)?.media,expected));
      await activate(page,'wfc-grid2d-grid'); await runCommand(page,'set-camera',{x:'0.5',y:'0.5',zoom:'180'});
      await exactFrame(page,'wfc-grid2d-grid','wfc.grid2d.surface.grid',`${locale}-grid-180`);
      await runCommand(page,'set-camera',{x:'0.5',y:'0.5',zoom:'270'});
      await exactFrame(page,'wfc-grid2d-grid','wfc.grid2d.surface.grid',`${locale}-grid-270`);
      await activate(page,'wfc-grid2d-preview'); await runCommand(page,'set-camera',{x:'0.5',y:'0.5',zoom:'180'});
      await exactFrame(page,'wfc-grid2d-preview','wfc.grid2d.surface.preview',`${locale}-preview-180`);
      assert.deepEqual(errors,[],'Uncaught package browser errors');
      console.log(JSON.stringify({locale,engine,candidate:pin,editor:'passed',viewer:'not-tested',viewerEntries}));
    } finally {await context.close()}
  }
  console.log(JSON.stringify({editor:'passed',viewer:'not-tested',reason:'No viewer ingress was exercised; a package viewer route must be verified separately',viewerEntries}));
} finally {server.closeAllConnections();await new Promise<void>(done=>server.close(()=>done()));await browser.close()}
