import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,firstPaperBounds,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
async function run(browser:Browser,language:'en'|'de') {
 const source=join(out,language+'-text-drag-source.pdf'),script=join(import.meta.dir,'text-drag-viewport-oracle.py');
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:'pipe',stderr:'pipe',timeout:30000});if(r.exitCode!==0)throw Error((r.stderr.toString()+r.stdout.toString()).slice(-1400));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==='en'?'en-US':'de-DE','text-drag-'+language),evidence:any={phase:'fixture',error:''};
 try{
  evidence.source=call('fixture',source);evidence.phase='open';const opened=await pane.open(source,90000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  await pane.showTab('pdf.view');const zoom=await uiControl(pane.page,'pdf-view-zoom-in');const level=pane.page.locator('[data-ui-node-key="pdf-view-zoom-level"], [id$="/pdf-view-zoom-level"]').first();const before=await level.textContent();await zoom.click();
  await pane.page.waitForFunction(old=>{const n=document.querySelector('[data-ui-node-key="pdf-view-zoom-level"], [id$="/pdf-view-zoom-level"]');return !!n && n.textContent!==old},before,{timeout:30000});
  evidence.zoomBefore=before;evidence.zoomAfter=await level.textContent();
  const canvas=pane.page.locator('.semio-canvas-2d-host canvas').first(),paper=await canvas.evaluate(firstPaperBounds,{width:400,height:300});if(!paper)throw Error('page geometry unavailable');
  const from={x:paper.left+85*paper.zoom,y:paper.top+73*paper.zoom},to={x:from.x+40*paper.zoom,y:from.y+30*paper.zoom};
  const top=await pane.page.evaluate(({x,y})=>document.elementFromPoint(x,y)?.matches('.semio-canvas-2d-host canvas')??false,from);if(!top)throw Error('target point is obscured');
  evidence.phase='select';await pane.page.mouse.click(from.x,from.y);await pane.page.waitForTimeout(500);
  const canvasBox=await canvas.boundingBox();if(!canvasBox)throw Error('canvas geometry unavailable');const prior=join(out,language+'-drag-before.png'),held=join(out,language+'-drag-held.png');await canvas.screenshot({path:prior});
  evidence.phase='drag';await pane.page.mouse.move(from.x,from.y);await pane.page.mouse.down();try{await pane.page.mouse.move(to.x,to.y,{steps:12});await canvas.screenshot({path:held});await pane.shot(language+'-text-drag-preview')}finally{await pane.page.mouse.up()}
  evidence.geometry={paper,canvas:canvasBox,from,to};const vr=Bun.spawnSync([...python,join(import.meta.dir,'text-drag-preview-oracle.py'),prior,held,JSON.stringify(evidence.geometry)],{stdout:'pipe',stderr:'pipe'});if(vr.exitCode!==0)throw Error('preview oracle: '+vr.stderr.toString().slice(-800));evidence.preview=JSON.parse(vr.stdout.toString());evidence.phase='save';const saved=await pane.save(language+'-text-drag.pdf',180000);if(!saved.bytes.byteLength)throw Error('empty save');evidence.saved=call('check',source,saved.path,'40','30');
  evidence.phase='reopen';const reopened=await pane.open(saved.path,90000);if(!reopened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(reopened.notice);const again=await pane.save(language+'-text-drag-reopened.pdf',180000);if(!again.bytes.byteLength)throw Error('empty reopened save');evidence.reopened=call('check',source,again.path,'40','30');evidence.phase='complete';
 }catch(error){evidence.error=String(error).slice(0,1200)}finally{verdicts.push({step:language+': text drag after zoom survives Save and reopen',pass:evidence.phase==='complete',evidence});try{consoleVerdict(language+' text drag',pane)}finally{await pane.context.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
