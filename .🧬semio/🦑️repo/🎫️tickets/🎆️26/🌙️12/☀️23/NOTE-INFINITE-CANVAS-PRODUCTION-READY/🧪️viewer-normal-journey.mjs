/** 👁️ Candidate only: create a Note archive and exercise the normal read-only viewer entrance. */
import { join } from 'node:path';
import { blocks, clearNote, insert, journey, mod, palette, persisted, plain, scene, settled, spot, url, servedSiteIdentity } from './🐍️journey-lib.mjs';

import { requireCandidateRelease } from './📦️candidate-release.mjs';

const expected = process.env.NOTE_CANDIDATE_ARTIFACT;
const candidateUrl = process.env.SEMIO_PROBE_URL;
if (expected !== undefined) await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);

const viewerSelector='[data-surface-id*="note-view-composite"]';
const content='viewer archive journey';
const hostAnchor='const onAction = reactExports.useCallback(\n    async (requested, submittedOrigin, propagateFailure = false, lifecycle, requiredOperationOwner) => {';
const actorAnchor='const onBrowserActorIntent = reactExports.useCallback(async (runtimeKey, captured, surfaceKey, intent) => {';
const count=(text,part)=>text.split(part).length-1;
const matchBlock=data=>data?.document?.blocks?.length===1 && plain(data.document.blocks[0])===content;
async function waitViewer(page,timeout=20000){const end=Date.now()+timeout;let result=null;while(Date.now()<end){result=await scene(page,viewerSelector).catch(()=>null);if(matchBlock(result))return result;await page.waitForTimeout(200)}return result}
async function editorArchives(page){
 return page.evaluate(async()=>{
  const database=await new Promise((resolve,reject)=>{const request=indexedDB.open('semio.backbone');request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});
  try{if(!database.objectStoreNames.contains('documents'))return [];const store=database.transaction('documents').objectStore('documents');const ask=request=>new Promise((resolve,reject)=>{request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});const [keys,values]=await Promise.all([ask(store.getAllKeys()),ask(store.getAll())]);
   return keys.flatMap((key,index)=>{const name=String(key),value=values[index];if(!name.startsWith('browser:data/os/autosave/note-s.note.note_1_editor\0'))return [];const raw=value.mirror?.staged?.archive??value.archive;if(!raw)return [];const bytes=raw instanceof Uint8Array?raw:raw instanceof ArrayBuffer?new Uint8Array(raw):null;return bytes?[{key:name,generation:value.generation??0,bytes:Array.from(bytes)}]:[]});
  }finally{database.close()}
 });
}
async function chooseArchive(page,file,empty){const chooser=page.waitForEvent('filechooser',{timeout:10000});if(empty)await page.getByRole('button',{name:'Open file…'}).click({timeout:8000});else await page.locator('[id="framework.document.open"]').click({timeout:8000});await (await chooser).setFiles(file)}

const report=await journey('viewer-normal-entry-candidate',async(_,{context,open,check,out,lines,artifact})=>{
 if (expected !== undefined && artifact !== expected) throw Error("The release changed before opening the journey.");
 let traced=process.env.NOTE_VIEWER_DEV_TRACE==='1';
 if(!traced)await context.route('**/*renderer*.js',async route=>{
  const response=await route.fetch(),body=await response.text(),host=count(body,hostAnchor),actor=count(body,actorAnchor);
  if(!host&&!actor)return route.fulfill({response,body});
  if(host!==1||actor!==1)return route.fulfill({response,body});
  traced=true;const observed=body.replace(hostAnchor,"globalThis.__viewerHostTraceLoaded = true;\n"+hostAnchor+"\n      if (globalThis.__viewerTrace) globalThis.__viewerTrace.push({route:'host',action:requested.action});").replace(actorAnchor,"globalThis.__viewerActorTraceLoaded = true;\n"+actorAnchor+"\n    if (globalThis.__viewerTrace) globalThis.__viewerTrace.push({route:'actor-intent'});");
  return route.fulfill({response,body:observed});
 });
 if(process.env.NOTE_VIEWER_DIAG_FOLDER==='1')await context.route('**/*backbone-worker*.js',async route=>{
  const response=await route.fetch(),body=await response.text();
  const call="const response = await folderFetchV1(`${folderEnvelopeUrl(binding, state2.config.documentId)}${state2.folderBootstrapped ? \"\" : \"&opened=1\"}`, void 0, {";
  const anchor="if (!response.ok) throw new Error(`folder backbone read failed (${response.status})`);\n    const archive = new Uint8Array(await response.arrayBuffer());";
  if(count(body,call)!==1||count(body,anchor)!==1){check('folder diagnostic anchors are unique',false,{call:count(body,call),anchor:count(body,anchor)});return route.fulfill({response,body})}
  const injected=body.replace(call,"const __viewerPollPath = `${folderEnvelopeUrl(binding, state2.config.documentId)}${state2.folderBootstrapped ? \"\" : \"&opened=1\"}`;\n    const response = await folderFetchV1(__viewerPollPath, void 0, {").replace(anchor,"if (!response.ok) { console.warn(\"[viewer-folder-observation]\", JSON.stringify({method:\"GET\",path:__viewerPollPath,status:response.status,transport:isBrowserFolderPathV1(binding.path)?\"in-process-browser-folder\":\"network-fetch\",deleted:response.headers.get(\"x-semio-folder\")})); throw new Error(`folder backbone read failed (${response.status})`); }\n    const archive = new Uint8Array(await response.arrayBuffer());");
  return route.fulfill({response,body:injected});
 });
 console.log(JSON.stringify({kind:'context-policy',sharedBrowserContext:true,closeEditorBeforeViewer:process.env.NOTE_VIEWER_CLOSE_EDITOR==='1'}));
 const editorUrl=new URL(url);editorUrl.searchParams.set('role','editor');const editor=await open({at:editorUrl.href});
 check('action observation is available',traced);if(!traced)return;
 await clearNote(editor);await insert(editor,'text',await spot(editor,0.3,0.3));await editor.keyboard.type(content);await editor.keyboard.press(mod+'+Enter');await settled(editor);
 const made=await blocks(editor);check('editor creates one exact text block',made.length===1&&plain(made[0])===content,made.map(plain));if(made.length!==1||plain(made[0])!==content)return;
 const pending=editor.waitForEvent('download',{timeout:30000});await palette(editor,'Export Document',/^Export Document/);const downloaded=await pending;const archive=join(out,'viewer-source.semio-archive');await downloaded.saveAs(archive);check('editor exports an archive',downloaded.suggestedFilename().endsWith('.semio-archive'),downloaded.suggestedFilename());
 const saved=await persisted(editor,'',30000);check('editor has stable local storage before viewer opens',Boolean(saved.records&&saved.digest));
 const editorBefore=await editorArchives(editor);check('one editor archive is available before viewer opens',editorBefore.length===1,{count:editorBefore.length,bytes:editorBefore.map(row=>row.bytes.length)});
 const checkEditor=async()=>{if(editor.isClosed())return;const after=await editorArchives(editor);const identical=editorBefore.length===1&&after.length===1&&editorBefore[0].key===after[0].key&&editorBefore[0].bytes.length===after[0].bytes.length&&editorBefore[0].bytes.every((byte,index)=>byte===after[0].bytes[index]);check('editor archive remains byte-identical after viewer opens',identical,{before:editorBefore.map(row=>({key:row.key,generation:row.generation,bytes:row.bytes.length})),after:after.map(row=>({key:row.key,generation:row.generation,bytes:row.bytes.length}))});check('editor archive generation remains unchanged',editorBefore.length===1&&after.length===1&&editorBefore[0].key===after[0].key&&editorBefore[0].generation===after[0].generation,{before:editorBefore.map(row=>row.generation),after:after.map(row=>row.generation)});const displayed=await blocks(editor).catch(()=>[]);check('editor still displays the original block',displayed.length===1&&displayed[0].id===made[0].id&&plain(displayed[0])===content,displayed.map(row=>({id:row.id,text:plain(row)})))};
 if(process.env.NOTE_VIEWER_CLOSE_EDITOR==='1'){
  let closeDialog=null;editor.on('dialog',async dialog=>{closeDialog={type:dialog.type(),message:dialog.message()};await dialog.dismiss()});
  const closed=editor.waitForEvent('close',{timeout:8000}).then(()=>true,()=>false);await editor.close({runBeforeUnload:true});const didClose=await closed;check('editor page closes normally before viewer opens',didClose,{closeDialog});if(!didClose)return;
 }
 const viewerUrl=new URL(url);viewerUrl.searchParams.set('role','viewer');const viewer=await open({at:viewerUrl.href,boot:false});
 await viewer.locator(viewerSelector).first().waitFor({timeout:60000});await scene(viewer,viewerSelector);
 const initial=await viewer.evaluate(selector=>{const p=window.__inkProps(selector);return {surface:p?.node?.surfaceId,interactive:p?.node?.inkCanvas?.interactive}},viewerSelector);check('normal URL mounts the viewer in read-only mode',initial.interactive===false&&initial.surface?.includes('#viewer'),initial);
 const coverage=await viewer.evaluate(()=>({host:globalThis.__viewerHostTraceLoaded===true,actor:globalThis.__viewerActorTraceLoaded===true}));check('viewer action tracing is active',coverage.host&&coverage.actor,coverage);if(!coverage.host||!coverage.actor)return;
 await viewer.evaluate(()=>{globalThis.__viewerTrace=[]});const prompt=viewer.getByRole('button',{name:'Open file…'});await chooseArchive(viewer,archive,await prompt.isVisible());
 const first=await waitViewer(viewer);check('viewer opens exactly the exported block',matchBlock(first)&&first.document.blocks[0].id===made[0].id,{id:first?.document?.id,blocks:first?.document?.blocks?.map(x=>({id:x.id,text:plain(x)}))});if(!matchBlock(first))return;
 const region=viewer.locator(viewerSelector).first();await region.focus();await viewer.keyboard.press('Tab');const target=first.document.blocks[0].id;const focused=await viewer.waitForFunction(id=>document.activeElement?.getAttribute('data-ink-block-id')===id,target,{timeout:5000}).then(()=>true,()=>false);check('Tab focuses the read-only block',focused,target);
 await region.focus();await viewer.keyboard.press('ArrowRight');await viewer.keyboard.press('Delete');await viewer.waitForTimeout(800);const after=await scene(viewer,viewerSelector).catch(()=>null);const navigationTrace=await viewer.evaluate(()=>globalThis.__viewerTrace);
 check('viewer navigation and Delete preserve the exact block',matchBlock(after)&&after.document.blocks[0].id===target,{id:after?.document?.id,blocks:after?.document?.blocks?.map(x=>x.id)});
 check('viewer emits no guest actions during navigation',navigationTrace.length===0,navigationTrace);
 const notices=viewer.locator('[data-semio-transient-notice]');for(const close of await notices.getByRole('button',{name:/^Close/}).all())await close.click().catch(()=>{});
 const beforeSecond=await viewer.evaluate(()=>globalThis.__viewerTrace.length);
 try{await chooseArchive(viewer,archive,false)}catch(error){check('second archive chooser opens',false,String(error));await checkEditor();return}
 const secondNotice=viewer.locator('[data-semio-transient-notice]').filter({hasText:/Opened .* as a new document/i}).first();const blocked=viewer.getByRole('alertdialog').filter({hasText:/Unsaved changes/i}).first();const completed=await Promise.race([secondNotice.waitFor({timeout:20000}).then(()=>true,()=>false),blocked.waitFor({timeout:20000}).then(()=>false,()=>false)]);const second=await waitViewer(viewer,5000);const trace=(await viewer.evaluate(()=>globalThis.__viewerTrace)).slice(beforeSecond);
 check('second archive opens as a new viewer document',completed&&matchBlock(second)&&second.document.blocks[0].id===target,{completed,id:second?.document?.id,blocks:second?.document?.blocks?.map(x=>x.id)});
 check('second open does not request a viewer checkpoint',!trace.some(item=>item.action==='commitCheckpoint'),trace);
 check('second open does not show an unsaved-changes dialog',await viewer.getByRole('alertdialog').filter({hasText:/Unsaved changes/i}).count()===0);
 await checkEditor();
 if(process.env.NOTE_VIEWER_DIAG_FOLDER==='1')console.log(JSON.stringify({kind:'folder-observations',rows:lines.filter(line=>line.includes('[viewer-folder-observation]'))}));
},{boot:false});
if (expected !== undefined) await requireCandidateRelease(candidateUrl, expected, servedSiteIdentity);
if(report.failed)process.exitCode=1;
