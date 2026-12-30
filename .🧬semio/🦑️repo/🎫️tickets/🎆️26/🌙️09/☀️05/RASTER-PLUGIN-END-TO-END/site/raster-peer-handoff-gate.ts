import assert from 'node:assert/strict';
import {randomUUID} from 'node:crypto';
import {fileURLToPath} from 'node:url';
import type {Browser,Page} from 'playwright';
import sharp from 'sharp';
import {decodeBackboneWorkerRequest,decodeBackboneWorkerResponse} from '@semio-tech/framework/backbone';
import {parseDocumentBackboneTransportMessage} from '../../../../../../../../🧰️framework/🔨️modules/🛰️backbone/🔀️message/🟦️.ts';
import {boot,choose,menu,pixels} from './raster-archive-gate';
import {emptyExample,waitForImport} from './raster-release-browser';
import {installPeerProbeV1,tagPeerPageV1} from './raster-peer-handoff-instrument';
import fixture from './raster-recovery-handoff.fixture.json';
import {storedIdsV1,latestStatusV1,trackedCoverageV1,trackedArchiveReceiptV1} from './raster-peer-witness';

const timeout=180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1), surface='[data-surface-id$=":raster-composite"]';
type Probe={from:string;role:string;event:string;token?:string;channel?:string;bytes?:number[];name?:string;granted?:boolean};
async function probe(page:Page):Promise<Probe[]>{return page.evaluate(()=>(window as any).__peerProbe.events);}
async function waitProbe(page:Page,check:(events:Probe[])=>boolean):Promise<void>{const end=Date.now()+timeout;while(!check(await probe(page))){assert.ok(Date.now()<end,'Required worker relay witness missing');await page.waitForTimeout(100);}}
async function command(page:Page,role:string,action:string):Promise<void>{const token=randomUUID();await page.evaluate(([action,token])=>(window as any).__peerProbe.send(action,token),[action,token]);await waitProbe(page,events=>events.some(e=>e.role===role&&e.event===(action==='hold'?'hold-ready':'released')&&e.token===token));}
async function status(page:Page,documentId:string,predicate:(status:any)=>boolean,since=0):Promise<void>{const end=Date.now()+timeout;for(;;){const rows=await page.evaluate(()=>(window as any).__peerProbe.wire.slice(since).filter((x:any)=>x.direction==='out').map((x:any)=>x.bytes),since);for(const row of rows){try{const m:any=decodeBackboneWorkerResponse(Uint8Array.from(row));if(m.kind==='event'&&m.documentId===documentId&&m.event?.kind==='status'&&predicate(m.event))return;}catch{}}assert.ok(Date.now()<end,'Expected exact document status was not observed');await page.waitForTimeout(200);}}
async function responses(page:Page,since:number):Promise<any[]>{
 const rows=await page.evaluate(since=>(window as any).__peerProbe.wire.slice(since).filter((x:any)=>x.direction==='out').map((x:any)=>x.bytes),since),out:any[]=[];
 for(const row of rows)try{out.push(decodeBackboneWorkerResponse(Uint8Array.from(row)));}catch{}
 return out;
}
async function waitStored(page:Page,documentId:string,ids:readonly string[],since:number):Promise<void>{
 const end=Date.now()+timeout;for(;;){const stored=storedIdsV1(await responses(page,since),documentId);if(ids.every(id=>stored.has(id)))return;assert.ok(Date.now()<end,'Exact follower IDs were not acknowledged as durable by the worker');await page.waitForTimeout(200);}
}
async function coverageRows(page:Page,since:number):Promise<{direction:string;value:any}[]>{
 const rows=await page.evaluate(since=>(window as any).__peerProbe.wire.slice(since),since),out:{direction:string;value:any}[]=[];
 for(const row of rows)assert.ok(!row.oversize,`Peer proof wire frame exceeded the capture limit (${row.oversize} bytes)`);
 for(const row of rows)try{const bytes=Uint8Array.from(row.bytes);out.push({direction:row.direction,value:row.direction==='out'?decodeBackboneWorkerResponse(bytes):decodeBackboneWorkerRequest(bytes)});}catch{}
 return out;
}
async function waitCoverage(page:Page,documentId:string,ids:readonly string[],digest:string,since:number):Promise<void>{
 const end=Date.now()+timeout;for(;;){if(trackedCoverageV1(await coverageRows(page,since),documentId,ids,digest))return;assert.ok(Date.now()<end,'Exact tracked archive coverage receipt missing');await page.waitForTimeout(200);}
}
async function lockOwner(page:Page,key:string):Promise<string>{
 const held=await page.evaluate(async key=>(await navigator.locks.query()).held?.filter(row=>row.name==='semio-browser-documents:'+key).map(row=>row.clientId)??[],key);
 assert.equal(held.length,1,'Expected one browser document lock holder');assert.ok(held[0],'Lock client identity unavailable');return held[0]!;
}
async function waitArchiveReceipt(page:Page,documentId:string,digest:string,since:number):Promise<any>{
 const end=Date.now()+timeout;for(;;){const receipt=trackedArchiveReceiptV1(await coverageRows(page,since),documentId,digest,"unavailable");if(receipt)return receipt;assert.ok(Date.now()<end,'Exact unrelated archive refusal receipt missing');await page.waitForTimeout(200);}
}
async function archive(page:Page,documentId:string):Promise<{key:string;digest:string}>{
 const found=await page.evaluate(async documentId=>{
  const db=await new Promise<IDBDatabase>((ok,fail)=>{const request=indexedDB.open('semio-browser-documents');request.onsuccess=()=>ok(request.result);request.onerror=()=>fail(request.error);});
  try{
   const heads=await new Promise<{key:string;documentId:string}[]>((ok,fail)=>{const request=db.transaction('heads').objectStore('heads').getAll();request.onsuccess=()=>ok(request.result);request.onerror=()=>fail(request.error);});
   const head=heads.find(row=>row.documentId===documentId||row.key===documentId);
   if(!head)return null;
   const bytes=await new Promise<Uint8Array>((ok,fail)=>{const request=db.transaction('archives').objectStore('archives').get(head.key);request.onsuccess=()=>ok(request.result);request.onerror=()=>fail(request.error);});
   if(!(bytes instanceof Uint8Array))return null;
   const hash=await crypto.subtle.digest('SHA-256',new Uint8Array(bytes));
   const digest=Array.from(new Uint8Array(hash),byte=>byte.toString(16).padStart(2,'0')).join('');
   return {key:head.key,digest};
  }finally{db.close();}
 },documentId);
 assert.ok(found,'Exact persisted browser document missing');return found;
}
type RasterLayer={id:string;imageKey?:string;visible:boolean};
async function stack(page:Page):Promise<RasterLayer[]>{return JSON.parse(await page.locator(surface).first().getAttribute('data-layers-json')??'[]');}
async function mark(page:Page,id:string):Promise<string>{
 const row=fixture.marks.find(mark=>mark.id===id);assert.ok(row);
 const rgba=Buffer.alloc(fixture.width*fixture.height*4);rgba.set(row.rgba,(row.y*fixture.width+row.x)*4);
 const png=await sharp(rgba,{raw:{width:fixture.width,height:fixture.height,channels:4}}).png().toBuffer();
 const before=(await stack(page)).flatMap(layer=>layer.imageKey?[layer.imageKey]:[]);
 await choose(page,'Import Image',{name:id+'.png',mimeType:'image/png',buffer:png});await waitForImport(page,before);
 const added=(await stack(page)).filter(layer=>layer.imageKey&&!before.includes(layer.imageKey));
 assert.equal(added.length,1,'Expected one imported fixture layer');return added[0]!.id;
}
async function setVisible(page:Page,id:string,visible:boolean):Promise<void>{
 const artifact=page.getByRole('tab',{name:'Artifact',exact:true}).or(page.getByRole('button',{name:'Artifact',exact:true})).filter({visible:true}).first();
 const row=page.locator(`[role="treeitem"][id$=${JSON.stringify(id)}]`).filter({visible:true});
 if(!(await row.isVisible()))await artifact.press('Enter');
 await row.waitFor({timeout});await row.press('Enter');
 await row.and(page.getByRole('treeitem',{selected:true})).waitFor({timeout});
 const inspection=page.getByRole('button',{name:'Inspection',exact:true}).filter({visible:true}).first();
 if(await inspection.getAttribute('aria-pressed')!=='true')await inspection.click();
 const toggle=page.locator('[id$=".visible.input"]:visible').first();await toggle.waitFor({timeout});
 assert.equal(await toggle.getAttribute('aria-pressed'),String(!visible));
 await toggle.focus();await page.keyboard.press('Space');
 const witness=await page.waitForFunction(({surface,id,visible})=>JSON.parse(document.querySelector(surface)?.getAttribute('data-layers-json')??'[]').some((layer:RasterLayer)=>layer.id===id&&layer.visible===visible),{surface,id,visible},{timeout});
 await witness.dispose();
}
async function exactPixels(page:Page,ids:string[]):Promise<void>{const image=await pixels(page),expected=Buffer.alloc(512*512*4),left=(512-fixture.width)/2,top=(512-fixture.height)/2;for(const id of ids){const row=fixture.marks.find(mark=>mark.id===id);assert.ok(row);expected.set(row.rgba,((top+row.y)*512+left+row.x)*4);}assert.deepEqual([image.info.width,image.info.height,image.info.channels],[512,512,4]);assert.ok(image.data.equals(expected),'Recovered archive pixels differ from the independent fixture');}
async function waitExactPixels(page:Page,ids:string[]):Promise<void>{const end=Date.now()+timeout;for(;;){try{await exactPixels(page,ids);return;}catch(error){if(Date.now()>=end)throw error;await page.waitForTimeout(200);}}}
async function openRecent(page:Page,id?:string):Promise<string>{await menu(page,'File','Recent Documents');const dialog=page.locator('[data-semio-documents]').filter({visible:true}).last();await dialog.waitFor({timeout});const exact=id?dialog.locator('[data-document-open]').filter({hasText:'Recovery Handoff'}):dialog.locator('[data-document-open][aria-current=true]');await exact.waitFor({timeout});const key=await exact.getAttribute('data-document-open');assert.ok(key);if(id){assert.equal(key,id);await exact.click();await dialog.waitFor({state:'hidden',timeout});}else await dialog.getByRole('button',{name:'Close',exact:true}).click();return key;}

/** 🧪️ Runs only by explicit invocation against a supplied packed site; no published scenario is registered. */
async function verifyPeerRecoveryV1(browser:Browser,origin:string,folder:string,writerSurvives:boolean):Promise<void>{
 const context=await browser.newContext({locale:'en-US',viewport:{width:1600,height:1050},acceptDownloads:true,serviceWorkers:'block'}),channel='semio-test-'+randomUUID(),errors:string[]=[];
 try{
  const worker=await installPeerProbeV1(context,folder,channel);await context.addInitScript({path:fileURLToPath(new URL('./acceptance-harness.js',import.meta.url))});
  const a=await context.newPage();await tagPeerPageV1(a,worker,channel,'writer');a.on('pageerror',e=>errors.push(e.message));await boot(a,origin);await waitProbe(a,es=>es.some(e=>e.role==='writer'&&e.event==='instrumented'));await emptyExample(a);await mark(a,'durable-a');
  const stagedLayer=writerSurvives?await mark(a,'pending-b'):undefined;
  if(stagedLayer)await setVisible(a,stagedLayer,false);
  await a.keyboard.press('ControlOrMeta+S');await a.locator('[data-notice-code="shell.documentTransfer.document-saved"]').filter({visible:true}).last().waitFor({timeout});
  await menu(a,'File','Recent Documents');const dialog=a.locator('[data-semio-documents]').filter({visible:true}).last(),current=dialog.locator('[data-document-open][aria-current=true]');await current.waitFor({timeout});const documentId=await current.getAttribute('data-document-open');assert.ok(documentId);await current.locator('xpath=..').getByRole('button',{name:/^Rename /}).click();await dialog.getByRole('textbox',{name:'New name'}).fill('Recovery Handoff');await dialog.getByRole('button',{name:'Rename',exact:true}).click();await dialog.getByRole('button',{name:'Close',exact:true}).click();const initial=await archive(a,documentId);
  const b=await context.newPage();await tagPeerPageV1(b,worker,channel,'follower');b.on('pageerror',e=>errors.push(e.message));await boot(b,origin);await waitProbe(b,es=>es.some(e=>e.role==='follower'&&e.event==='instrumented'));await openRecent(b,documentId);await exactPixels(b,['durable-a']);const lockName='semio-browser-documents:'+initial.key;
  await waitProbe(a,es=>es.some(e=>e.role==='writer'&&e.event==='lock'&&e.name===lockName&&e.granted===true)&&es.some(e=>e.role==='follower'&&e.event==='lock'&&e.name===lockName&&e.granted===false));const originalLock=await lockOwner(a,initial.key);await command(a,'writer','hold');
  const before=(await probe(b)).length,pendingStart=await b.evaluate(()=>(window as any).__peerProbe.wire.length);if(stagedLayer)await setVisible(b,stagedLayer,true);else await mark(b,'pending-b');await waitProbe(b,es=>es.slice(before).some(e=>e.role==='follower'&&e.event==='sent'));const emitted=(await probe(b)).slice(before).filter(e=>e.role==='follower'&&e.event==='sent'&&e.bytes);const ids:string[]=[];for(const event of emitted){const parsed=parseDocumentBackboneTransportMessage(Uint8Array.from(event.bytes!));if(parsed.kind==='atomic-part')throw Error('Atomic follower frame requires native whole-group proof');ids.push(...parsed.envelopes.map(e=>e.mutation_id));}assert.ok(ids.length&&new Set(ids).size===ids.length,'Distinct exact follower edit IDs required');if(writerSurvives)assert.deepEqual([emitted.length,ids.length],[1,1],'Visibility witness must send one ordinary envelope');await waitProbe(a,es=>emitted.every(sent=>es.some(e=>e.role==='writer'&&e.event==='held'&&e.channel===sent.channel&&JSON.stringify(sent.bytes)===JSON.stringify(e.bytes))));await status(b,documentId,s=>s.pendingMutations>=ids.length,pendingStart);
  const foreignStart=await b.evaluate(()=>(window as any).__peerProbe.wire.length);await mark(a,'foreign-c');await a.keyboard.press('ControlOrMeta+S');const end=Date.now()+timeout;let foreign=await archive(a,documentId);while(foreign.digest===initial.digest){assert.ok(Date.now()<end,'Writer never stored unrelated archive');await a.waitForTimeout(250);foreign=await archive(a,documentId);}assert.equal(foreign.key,initial.key);await exactPixels(a,['durable-a','foreign-c']);
  if(writerSurvives){const stale=await waitArchiveReceipt(b,documentId,foreign.digest,foreignStart);assert.equal(stale.coveredLocalEditIds?.length??0,0,'Unrelated archive claimed edit coverage');}
  const beforeClose=await responses(b,pendingStart),latest=latestStatusV1(beforeClose,documentId),premature=storedIdsV1(beforeClose,documentId);
  assert.ok(latest&&latest.pendingMutations===ids.length,'Follower pending count changed before the isolated writer settled');
  assert.equal((await probe(b)).slice(before).filter(e=>e.role==='follower'&&e.event==='sent').length,emitted.length,'Additional follower frames were emitted after capture');assert.ok(ids.every(id=>!premature.has(id)),'Unrelated writer archive acknowledged a follower edit');
  const settlementStart=await b.evaluate(()=>(window as any).__peerProbe.wire.length);
  if(writerSurvives){
   await command(a,'writer','release');await waitProbe(a,es=>emitted.every(sent=>es.some(e=>e.role==='writer'&&e.event==='delivered'&&e.channel===sent.channel&&JSON.stringify(sent.bytes)===JSON.stringify(e.bytes))));
   await waitExactPixels(a,['durable-a','pending-b','foreign-c']);await a.keyboard.press('ControlOrMeta+S');const until=Date.now()+timeout;let saved=await archive(a,documentId);while(saved.digest===foreign.digest){assert.ok(Date.now()<until,'Original writer did not persist the follower edit');await a.waitForTimeout(250);saved=await archive(a,documentId);}assert.equal(saved.key,foreign.key);
   await waitCoverage(b,documentId,ids,saved.digest,settlementStart);await waitStored(b,documentId,ids,settlementStart);await status(b,documentId,s=>s.persisted===true&&s.pendingMutations===0,settlementStart);
   assert.equal(await lockOwner(a,initial.key),originalLock,'Original writer lock holder changed');assert.ok(!(await probe(a)).some(e=>e.role==='follower'&&e.event==='lock'&&e.name===lockName&&e.granted===true),'Follower acquired writer lock');assert.equal(a.isClosed(),false);
  }else{
   await a.close();await waitStored(b,documentId,ids,settlementStart);await status(b,documentId,s=>s.persisted===true&&s.pendingMutations===0,settlementStart);const saved=await archive(b,documentId);assert.equal(saved.key,foreign.key);assert.notEqual(saved.digest,foreign.digest,'Follower did not store the recovered archive');
  }
  await exactPixels(b,['durable-a','pending-b','foreign-c']);await b.reload({waitUntil:'commit'});await b.locator('html[data-semio-os-ready]').waitFor({timeout});await openRecent(b,documentId);await exactPixels(b,['durable-a','pending-b','foreign-c']);if(writerSurvives){assert.equal(await lockOwner(a,initial.key),originalLock);assert.ok(!(await probe(a)).some(e=>e.role==='follower'&&e.event==='lock'&&e.name===lockName&&e.granted===true));}await menu(b,'File','New');assert.equal(await b.getByRole('alertdialog',{name:'Save this document first?'}).count(),0,'Recovered document did not close settled');assert.deepEqual(errors,[]);console.log('Follower exact mutation IDs observed',ids);
 }finally{await context.close();}
}

/** 🧪️ Runs the opt-in successor takeover gate. */
export async function verifyRasterPeerHandoffV1(browser:Browser,origin:string,folder:string):Promise<void>{return verifyPeerRecoveryV1(browser,origin,folder,false);}
/** 🧪️ Runs the opt-in original-writer archive proof gate. */
export async function verifyRasterPeerWriterAckV1(browser:Browser,origin:string,folder:string):Promise<void>{return verifyPeerRecoveryV1(browser,origin,folder,true);}
