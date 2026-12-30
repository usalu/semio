import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {windowPanel} from './sweep-attachments-draft.ts';
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
async function run(browser:Browser,language:'en'|'de') {
 const folder=join(out,'compare-wide-'+language), script=join(import.meta.dir,'compare-wide-oracle.py');
 const result:any={phase:'fixture',error:'',rows:[],omitted:null};
 const call=(...args:string[])=>{const r=Bun.spawnSync([...python,script,...args],{stdout:'pipe',stderr:'pipe',timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString())};
 const pane=await session(browser,language==='en'?'en-US':'de-DE','compare-wide-'+language);
 try {
  result.fixture=call('fixture',folder);result.phase='open';
  const opened=await pane.open(join(folder,'after.pdf'),180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  const panel=await windowPanel(pane,'pdf.compare',language==='en'?'Compare':'Vergleich');
  result.phase='compare'; const button=await uiControl(panel,'pdf-compare-pick');
  const [chooser]=await Promise.all([pane.page.waitForEvent('filechooser',{timeout:30000}),button.click()]);await chooser.setFiles(join(folder,'before.pdf'));
  const text=language==='en'?'Text changed':'Text geändert';
  await panel.getByText(text,{exact:false}).first().waitFor({state:'visible',timeout:180000});
  result.phase='scan';const seen=new Map<number,string>();let omitted='';
  const box=await panel.boundingBox();if(!box)throw Error('compare panel has no geometry');await pane.page.mouse.move(box.x+box.width/2,box.y+box.height/2);
  for(let turn=0;turn<100;turn++){
   const snapshot=await panel.evaluate(node=>{const matches=[...node.querySelectorAll('[data-ui-node-key],[id]')];return {rows:matches.map(n=>({id:n.getAttribute('data-ui-node-key')??n.id,text:(n.textContent??'').trim()})).filter(x=>/pdf-compare-change-\d+$/u.test(x.id)),omitted:matches.filter(n=>(n.getAttribute('data-ui-node-key')??n.id).endsWith('pdf-compare-omitted')).map(n=>(n.textContent??'').trim())}});
   for(const row of snapshot.rows){const m=row.id.match(/pdf-compare-change-(\d+)$/u);if(m)seen.set(Number(m[1]),row.text)}
   if(snapshot.omitted.length===1)omitted=snapshot.omitted[0];
   if(seen.size===100&&omitted)break;
   await pane.page.mouse.wheel(0,120);await pane.page.waitForTimeout(100);
  }
  result.rows=[...seen].sort((a,b)=>a[0]-b[0]);result.omitted=omitted;
  const prefix=language==='en'?'Further differences not listed: 5':'Weitere, nicht aufgeführte Unterschiede: 5';
  if(result.rows.length!==100||result.rows.some(([i,t]:[number,string],position:number)=>i!==position||!t.includes('OLD'+String(i+1).padStart(3,'0'))||!t.includes('NEW'+String(i+1).padStart(3,'0'))) || omitted!==prefix)throw Error('report rows/order/omitted mismatch');
  const status=panel.locator('[data-ui-node-key="pdf-compare-status"]');if(await status.count())await status.waitFor({state:'detached',timeout:30000});
  result.statusRetired=true;await pane.shot(language+'-compare-wide');result.phase='complete';
 }catch(error){result.error=String(error).slice(0,1400)}finally{verdicts.push({step:language+': wide Compare preserves listed changes',pass:result.phase==='complete',evidence:result});try{consoleVerdict(language+' compare wide',pane)}finally{await pane.context.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
