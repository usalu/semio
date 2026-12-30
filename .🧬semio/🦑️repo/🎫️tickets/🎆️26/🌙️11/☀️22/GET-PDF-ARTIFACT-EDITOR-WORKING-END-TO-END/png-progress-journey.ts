import type {Browser,Download} from 'playwright';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
import {python} from './command-python.ts';
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';

async function run(browser:Browser, locale:'en'|'de') {
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','png-progress-'+locale);
 const evidence:any={phase:'fixture',error:'',downloads:[],settleMs:3000};
 const filename=locale==='en'?'pages.zip':'seiten.zip';
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,join(import.meta.dir,'png-progress-oracle.py'),...args],{stdout:'pipe',stderr:'pipe',timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 const verifyBundle=async(download:Download)=>{
  evidence.filename=download.suggestedFilename();
  if(evidence.filename!==filename)throw Error('wrong ZIP filename');
  const output=join(out,locale+'-png-progress.zip');
  await download.saveAs(output);
  evidence.success=call('bundle',output);
 };
 try {
  const source=join(out,locale+'-png-progress.pdf');evidence.fixture=call('fixture',source);
  const opened=await pane.open(source,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  const manager=pane.page.locator('[data-slot="panel-tab-button"][id="os.task-manager"]:visible').first();
  await manager.click();const view=pane.page.locator('[data-semio-task-manager-window]:visible').first();await view.waitFor({state:'visible',timeout:15000});
  const jobRows=view.locator('[data-semio-task-manager-lane="job"]');
  if(await jobRows.count()!==0)throw Error('other live jobs prevent ownership proof');
  await pane.showTab('pdf.object');const button=await uiControl(pane.page,'pdf-export-all-png');
  const expected=locale==='en'?'Export all pages as PNG at 150 ppi':'Alle Seiten als PNG mit 150 ppi exportieren';
  if(!(await button.textContent()??'').includes(expected))throw Error('wrong inspector action');
  const {promise:completed,resolve:complete}=Promise.withResolvers<Download>();
  const capture=(download:Download)=>{evidence.downloads.push(download.suggestedFilename());complete(download)};
  pane.page.on('download',capture);
  const observe=async(probe:Promise<unknown>,observation:'job'|'progress')=>{
   const download=await Promise.race([probe.then(()=>null),completed]);
   if(download===null)return false;
   await verifyBundle(download);
   await pane.page.waitForTimeout(evidence.settleMs);
   if(evidence.downloads.length!==1)throw Error('export published multiple downloads');
   evidence.observation=observation;
   evidence.phase='completed-before-cancel';
   return true;
  };
  try {
   evidence.phase='cancel';await button.click();await manager.click();await view.waitFor({state:'visible',timeout:15000});
   const row=jobRows.filter({has:pane.page.locator('[data-semio-task-manager-cancel^="job:"]')});
   if(await observe(row.first().waitFor({state:'visible',timeout:30000}),'job'))return;
   if(await row.count()!==1)throw Error('job ownership ambiguous');
   const task=row.first();evidence.taskId=await task.getAttribute('data-semio-task-manager-task');
   if(!evidence.taskId?.startsWith('job:'))throw Error('not a spawned job');
   const progress=task.locator('[role="progressbar"]');
   const pattern=locale==='en'?/Rendering page [12] of 2|Encoding page [12] of 2/:/Seite [12] von 2 wird (?:gerendert|kodiert)/;
   if(await observe(pane.page.waitForFunction(({id,pattern})=>{const node=[...document.querySelectorAll('[data-semio-task-manager-task]')].find(x=>x.getAttribute('data-semio-task-manager-task')===id);const bar=node?.querySelector('[role="progressbar"]');return !!bar && new RegExp(pattern).test(bar.getAttribute('aria-valuetext')??'')}, {id:evidence.taskId,pattern:pattern.source},{timeout:30000}),'progress'))return;
   evidence.progress=await progress.getAttribute('aria-valuetext');evidence.screenshotSha256=createHash('sha256').update(await pane.shot(locale+'-png-progress')).digest('hex');
   const cancel=task.locator('[data-semio-task-manager-cancel]');if(await cancel.getAttribute('data-semio-task-manager-cancel')!==evidence.taskId)throw Error('wrong cancellation owner');
   await cancel.click();evidence.cancelClicked=true;await task.waitFor({state:'hidden',timeout:60000});
   await pane.page.waitForTimeout(evidence.settleMs);if(evidence.downloads.length)throw Error('cancelled export downloaded bytes');
  } finally {pane.page.off('download',capture)}
  evidence.phase='success';await pane.showTab('pdf.object');const again=await uiControl(pane.page,'pdf-export-all-png');
  const [download]=await Promise.all([pane.page.waitForEvent('download',{timeout:180000}),again.click()]);
  await verifyBundle(download);evidence.phase='complete';
 }catch(error){evidence.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+': PNG progress and cancel',pass:evidence.phase==='complete',evidence});try{consoleVerdict(locale+' PNG progress',pane)}finally{await pane.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
