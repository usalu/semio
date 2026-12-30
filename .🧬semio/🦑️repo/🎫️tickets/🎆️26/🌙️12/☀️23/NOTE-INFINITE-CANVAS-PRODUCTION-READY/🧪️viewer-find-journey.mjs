/** 🔎️ Current-host viewer Find probe with a prototype guest. */
import { join } from 'node:path';
import { blocks, clearNote, deliver, focusCanvas, journey, mod, palette, plain, scene, settled, until, url } from './🐍️journey-lib.mjs';
const selector='[data-surface-id*="note-view-composite"]', needle='viewer far needle';
const card=(id,x,text)=>({kind:'text',id,name:text,x,y:0,width:180,height:40,rotation:0,visible:true,locked:false,paragraphs:[{runs:[{text}]}],fontSize:14,fontWeight:'normal',align:'left'});
const report=await journey('viewer-find-source-candidate',async(_,{open,check,out})=>{
 const eu=new URL(url);eu.searchParams.set('role','editor');const editor=await open({at:eu.href});await clearNote(editor);
 await deliver(editor,'paste',{strings:{'application/x-semio-ink+json':JSON.stringify({schema:'ink.clipboard',blocks:[card('near',0,'viewer near'),card('far',10000,needle)]})}});
 const made=await until(editor,a=>a.length===2,30000);check('editor creates both separated blocks',made.length===2&&made.some(b=>plain(b)===needle),made.map(b=>({id:b.id,x:b.x,text:plain(b)})));if(made.length!==2)return;
 const far=made.find(b=>plain(b)===needle);const pending=editor.waitForEvent('download',{timeout:30000});await palette(editor,'Export Document',/^Export Document/);const download=await pending;const archive=join(out,'find.semio-archive');await download.saveAs(archive);
 const vu=new URL(url);vu.searchParams.set('role','viewer');const viewer=await open({at:vu.href,boot:false});const region=viewer.locator(selector).first();await region.waitFor({timeout:60000});await scene(viewer,selector);
 const prompt=viewer.getByRole('button',{name:'Open file…'});const chooser=viewer.waitForEvent('filechooser');await prompt.click();await (await chooser).setFiles(archive);
 let state;for(let i=0;i<100;i++){state=await scene(viewer,selector).catch(()=>null);if(state?.document?.blocks?.length===2)break;await viewer.waitForTimeout(200)}
 check('viewer opens the exact far block',state?.document?.blocks?.some(b=>b.id===far.id&&plain(b)===needle),state?.document?.blocks?.map(b=>({id:b.id,x:b.x,text:plain(b)})));if(!state?.document?.blocks?.some(b=>b.id===far.id))return;
 const target=region.locator('[data-ink-block-id]').filter({hasText:needle});await region.focus();for(let i=0;i<8&&(await target.count())>0;i++){await viewer.keyboard.press('+');await viewer.waitForTimeout(100)}
 const culled=await target.count()===0;check('far match starts outside the rendered viewport',culled,{id:far.id,count:await target.count()});if(!culled)return;
 const trace=await viewer.evaluate(()=>{globalThis.__viewerTrace=[];return {host:globalThis.__viewerHostTraceLoaded===true,actor:globalThis.__viewerActorTraceLoaded===true}});check('viewer action tracing is active',trace.host&&trace.actor,trace);
 await region.focus();await viewer.keyboard.press(mod+'+f');const field=viewer.getByRole('combobox').last();await field.waitFor({timeout:10000});const shortcutActions=await viewer.evaluate(()=>{const a=globalThis.__viewerTrace;globalThis.__viewerTrace=[];return a});check('Find shortcut uses the shell host event',shortcutActions.length===1&&shortcutActions[0].route==='host'&&shortcutActions[0].action==='hostEvent',shortcutActions);await field.fill(needle);const match=viewer.locator('[data-command-item-id]').filter({hasText:needle}).first();await match.waitFor({timeout:15000});check('shell shortcut exposes far text match',await match.count()===1);await field.press('Enter');
 await target.waitFor({state:'visible',timeout:10000});const inside=await target.evaluate(el=>{const r=el.getBoundingClientRect();return r.bottom>0&&r.right>0&&r.top<innerHeight&&r.left<innerWidth});check('selecting Find reveals the previously culled block',inside);await viewer.waitForTimeout(500);const actions=await viewer.evaluate(()=>globalThis.__viewerTrace);check('Find query and selection emit no viewer actions',actions.length===0,actions);
},{boot:false});if(report.failed)process.exitCode=1;
