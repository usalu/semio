import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
async function run(browser:Browser,locale:'en'|'de'){
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','svg-whole-'+locale),e:any={phase:'fixture',error:''};
 const call=(mode:string,path:string)=>{const r=Bun.spawnSync([...python,join(import.meta.dir,'svg-whole-oracle.py'),mode,path],{stdout:'pipe',stderr:'pipe',timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 try{const source=join(out,locale+'-svg-whole.pdf');e.fixture=call('fixture',source);const opened=await pane.open(source,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);e.phase='export';await pane.showTab('pdf.object');const button=await uiControl(pane.page,'pdf-export-all-svg');const label=locale==='en'?'Export all pages as SVG':'Alle Seiten als SVG exportieren';if(!(await button.textContent()??'').includes(label))throw Error('wrong action label');const [download]=await Promise.all([pane.page.waitForEvent('download',{timeout:90000}),button.click()]);e.filename=download.suggestedFilename();if(e.filename!=='document.svg')throw Error('wrong filename');const output=join(out,locale+'-svg-whole.svg');await download.saveAs(output);e.svg=call('svg',output);e.phase='complete'}catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+': whole document SVG',pass:e.phase==='complete',evidence:e});try{consoleVerdict(locale+' whole SVG',pane)}finally{await pane.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
