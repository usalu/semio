import type {Browser} from 'playwright';
import {join} from 'node:path';import {createHash} from 'node:crypto';
import {python} from './command-python.ts';
import {consoleVerdict,firstPaperBounds,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
type Mode='desktop'|'touch-native'|'touch-diagnostic';
async function run(browser:Browser,locale:'en'|'de',mode:Mode){
 const mobile=mode!=='desktop',context=await browser.newContext({locale:locale==='en'?'en-US':'de-DE',acceptDownloads:true,viewport:mobile?{width:390,height:844}:{width:1400,height:900},hasTouch:mobile,isMobile:mobile,deviceScaleFactor:1});
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','touch-hit-'+locale+'-'+mode,undefined,{context}),e:any={phase:'fixture',mode,status:'failed',error:''};
 try{
  const source=join(out,locale+'-'+mode+'-touch-hit.pdf');const r=Bun.spawnSync([...python,join(import.meta.dir,'touch-hit-oracle.py'),source],{stdout:'pipe',stderr:'pipe'});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1000));e.fixture=JSON.parse(r.stdout.toString());
  const opened=await pane.open(source,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  await pane.showTab('pdf.view');const zoom=await uiControl(pane.page,'pdf-view-zoom-out');for(let i=0;i<2;i++)await zoom.click();
  const canvas=pane.page.locator('.semio-canvas-2d-host canvas').first();await canvas.waitFor({state:'visible',timeout:30000});
  const before=await canvas.evaluate(firstPaperBounds,{width:400,height:300});if(!before)throw Error('before page bounds unavailable');
  const target=e.fixture.target,at={x:before.left+(target[0]+target[2])/2*before.zoom,y:before.top+(target[1]+target[3])/2*before.zoom};
  if(!await pane.page.evaluate(({x,y})=>document.elementFromPoint(x,y)?.matches('.semio-canvas-2d-host canvas')??false,at))throw Error('target obscured');
  await pane.page.evaluate(()=>{const w=window as any;w.__touchHitEvents=[];document.addEventListener('pointerdown',ev=>{if((ev.target as Element)?.matches('.semio-canvas-2d-host canvas'))w.__touchHitEvents.push({kind:'pointerdown',trusted:ev.isTrusted,pointerType:ev.pointerType})},true);document.addEventListener('dblclick',ev=>{if((ev.target as Element)?.matches('.semio-canvas-2d-host canvas'))w.__touchHitEvents.push({kind:'dblclick',trusted:ev.isTrusted})},true)});
  e.phase='gesture';if(mode==='desktop')await pane.page.mouse.dblclick(at.x,at.y);else if(mode==='touch-native'){await pane.page.touchscreen.tap(at.x,at.y);await pane.page.waitForTimeout(80);await pane.page.touchscreen.tap(at.x,at.y)}else{await pane.page.touchscreen.tap(at.x,at.y);await canvas.evaluate((node,point)=>node.dispatchEvent(new MouseEvent('dblclick',{bubbles:true,cancelable:true,clientX:point.x,clientY:point.y})),at)}
  await pane.page.waitForTimeout(1200);e.events=await pane.page.evaluate(()=>(window as any).__touchHitEvents);
  const dbl=e.events.filter((x:any)=>x.kind==='dblclick');
  if(mode==='touch-native'&&!dbl.some((x:any)=>x.trusted)){e.status='inconclusive';throw Error('browser did not produce trusted touch dblclick')}
  if(mode==='touch-diagnostic'&&(dbl.length!==1||dbl[0].trusted!==false))throw Error('diagnostic event provenance mismatch');
  if(mode==='desktop'&&!dbl.some((x:any)=>x.trusted))throw Error('mouse dblclick not trusted');
  if(mobile&&!e.events.some((x:any)=>x.kind==='pointerdown'&&x.trusted&&x.pointerType==='touch'))throw Error('touch pointer not observed');
  const field=pane.page.locator('input[data-canvas-text-edit]:visible');await field.waitFor({state:'visible',timeout:15000});e.value=await field.inputValue();if(e.value!=='TARGETMARK')throw Error('wrong editable object');
  e.before=before;e.after=await canvas.evaluate(firstPaperBounds,{width:400,height:300});e.at=at;if(!e.after)throw Error('after page bounds unavailable');
  if(mobile){if(Math.abs(e.after.zoom-e.before.zoom)<0.02)throw Error('touch fit did not change camera');e.postFitX=(at.x-e.after.left)/e.after.zoom;e.originalX=(target[0]+target[2])/2;if(Math.abs(e.postFitX-e.originalX)<5){e.status='inconclusive';throw Error('touch coordinate did not discriminate pre-fit and post-fit points')}}
  e.screenshotSha256=createHash('sha256').update(await pane.shot(locale+'-'+mode+'-touch-hit')).digest('hex');e.status='passed';e.phase='complete';
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+' '+mode+': double click text identity',pass:e.phase==='complete',evidence:e});try{consoleVerdict(locale+' '+mode+' touch hit',pane)}finally{await pane.close()}}
}
const handlers:Record<string,(browser:Browser)=>Promise<void>>={};for(const l of ['en','de'] as const)for(const m of ['desktop','touch-native','touch-diagnostic'] as const)handlers[l+'-'+m]=b=>run(b,l,m);await runSteps(Object.keys(handlers),handlers);
