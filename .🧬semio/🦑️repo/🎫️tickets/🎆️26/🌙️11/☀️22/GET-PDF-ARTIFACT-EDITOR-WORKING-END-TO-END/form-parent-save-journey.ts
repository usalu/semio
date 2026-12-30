import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,out,runSteps,session,verdicts} from './journey-kit.ts';
async function run(browser:Browser,locale:'en'|'de') {
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','form-parent-save-'+locale), e:any={phase:'fixture',error:''};
 const call=(file:string,...args:string[])=>{const r=Bun.spawnSync([...python,join(import.meta.dir,file),...args],{stdout:'pipe',stderr:'pipe',timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1200));return JSON.parse(r.stdout.toString().trimEnd().split('\n').at(-1)!)};
 try {
  const source=join(out,locale+'-form-parent-source.pdf');e.fixture=call('form-mcr-scope-fixture.py',source);
  let opened=await pane.open(source,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
  let previous=source;e.rounds=[];
  for(let n=1;n<=2;n++){
   e.phase='edit-'+n;const title='Form identity '+locale+' '+n;await pane.setTitle(locale,title);
   if(await pane.titleValue(locale)!==title)throw Error('metadata edit not visible');
   const saved=await pane.save(locale+'-form-parent-'+n+'.pdf',180000);
   const proof=call('form-parent-tree-oracle.py','compare',previous,saved.path,title);
   e.phase='reopen-'+n;opened=await pane.open(saved.path,180000);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error(opened.notice);
   if(await pane.titleValue(locale)!==title)throw Error('reopened metadata mismatch');
   e.rounds.push({proof,reopened:true,title});previous=saved.path;
  }
  e.phase='complete';
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+': Form parent identity save and reopen',pass:e.phase==='complete',evidence:e});try{consoleVerdict(locale+' Form parent save',pane)}finally{await pane.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
