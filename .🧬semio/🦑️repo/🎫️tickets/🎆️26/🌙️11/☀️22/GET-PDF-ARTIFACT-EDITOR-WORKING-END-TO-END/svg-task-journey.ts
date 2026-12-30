import {validSvgPageStatus} from "./svg-task-status.mjs";
import type {Browser} from 'playwright';import {join} from 'node:path';import {createHash} from 'node:crypto';
import {python} from './command-python.ts';import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
async function run(browser:Browser,locale:'en'|'de'){
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','svg-task-'+locale),e:any={phase:'fixture',error:'',timing:'unobserved',downloads:[],settleMs:3000};
 const call=(mode:string,path:string)=>{const r=Bun.spawnSync([...python,join(import.meta.dir,'svg-task-oracle.py'),mode,path],{stdout:'pipe',stderr:'pipe',timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 try{
  const source=join(out,locale+'-svg-task.pdf');e.fixture=call('fixture',source);const opened=await pane.open(source,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  const manager=pane.page.locator('[data-slot="panel-tab-button"][id="os.task-manager"]:visible').first();await manager.click();const view=pane.page.locator('[data-semio-task-manager-window]:visible').first();await view.waitFor({state:'visible',timeout:15000});const jobs=view.locator('[data-semio-task-manager-lane="job"]');if(await jobs.count())throw Error('other jobs prevent ownership proof');
  await pane.showTab('pdf.object');const button=await uiControl(pane.page,'pdf-export-all-svg');const label=locale==='en'?'Export all pages as SVG':'Alle Seiten als SVG exportieren';if(!(await button.textContent()??'').includes(label))throw Error('wrong action label');
  const received:any[]=[];const capture=(d:any)=>{received.push(d);e.downloads.push(d.suggestedFilename())};pane.page.on('download',capture);
  try{
   e.phase='timing';await button.click();await manager.click();await view.waitFor({state:'visible',timeout:15000});
   const until=Date.now()+10000;while(Date.now()<until&&!received.length&&await jobs.count()===0)await pane.page.waitForTimeout(50);
   if(received.length){e.timing='inconclusive';e.reason='export completed before observable cancellation'}
   else {
    if(await jobs.count()!==1)throw Error('no unique task or completed download');const row=jobs.first();e.taskId=await row.getAttribute('data-semio-task-manager-task');if(!e.taskId?.startsWith('job:'))throw Error('wrong task owner');
    const bar=row.locator('[role="progressbar"]');
    const deadline=Date.now()+10000;let observed=false;
    while(Date.now()<deadline&&!received.length){if(await bar.isVisible()){e.aria={label:await bar.getAttribute('aria-label'),value:await bar.getAttribute('aria-valuetext'),busy:await bar.getAttribute('aria-busy'),progress:await bar.getAttribute('data-semio-task-manager-progress'),now:await bar.getAttribute('aria-valuenow'),min:await bar.getAttribute('aria-valuemin'),max:await bar.getAttribute('aria-valuemax')};if(validSvgPageStatus(locale,e.aria)){observed=true;break}}if(!await row.isVisible())break;await pane.page.waitForTimeout(50)}
    if(!observed){const end=Date.now()+30000;while(!received.length&&Date.now()<end)await pane.page.waitForTimeout(50);if(!received.length)throw Error('task ended without progress or completed download');e.timing='inconclusive';e.reason='export completed before observable cancellation'}
    else{const cancel=row.locator('[data-semio-task-manager-cancel]');if(await cancel.getAttribute('data-semio-task-manager-cancel')!==e.taskId||!await cancel.isEnabled())throw Error('cancel ownership unavailable');
     e.screenshotSha256=createHash('sha256').update(await pane.shot(locale+'-svg-task')).digest('hex');await cancel.click();e.cancelClicked=true;await row.waitFor({state:'hidden',timeout:60000});await pane.page.waitForTimeout(e.settleMs);if(received.length)throw Error('cancelled SVG downloaded');e.timing='cancelled';}
   }
  }finally{pane.page.off('download',capture)}
  e.phase='completion';let download:any;if(e.timing==='inconclusive'){download=received[0]}else{await pane.showTab('pdf.object');const again=await uiControl(pane.page,'pdf-export-all-svg');[download]=await Promise.all([pane.page.waitForEvent('download',{timeout:180000}),again.click()])}
  e.filename=download.suggestedFilename();if(e.filename!=='document.svg')throw Error('wrong output name');const result=join(out,locale+'-svg-task.svg');await download.saveAs(result);e.svg=call('svg',result);e.phase='complete';
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+': SVG export with optional task observation',pass:e.phase==='complete',evidence:e});try{consoleVerdict(locale+' SVG task',pane)}finally{await pane.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
