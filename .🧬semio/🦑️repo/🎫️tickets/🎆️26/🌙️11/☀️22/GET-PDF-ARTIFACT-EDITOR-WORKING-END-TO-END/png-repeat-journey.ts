import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,out,runSteps,session,verdicts} from './journey-kit.ts';
const script=join(import.meta.dir,'png-repeat-zip-oracle.py');
function oracle(mode:string,path:string){const r=Bun.spawnSync([...python,script,mode,path],{stdout:'pipe',stderr:'pipe'});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-2000));return JSON.parse(r.stdout.toString())}
async function run(browser:Browser,locale:'en'|'de'){
 const pane=await session(browser,locale==='en'?'en-US':'de-DE','png-repeat-'+locale);
 const e={phase:'fixture',error:'',opened:false,fixture:null as unknown,download:'',result:null as unknown};
 try { const file=join(out,locale+'-png-repeat.pdf');e.fixture=oracle('fixture',file);const opened=await pane.open(file);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error('open not confirmed');e.opened=true;e.phase='export';const [download]=await Promise.all([pane.page.waitForEvent('download',{timeout:90000}),pane.act('export-document',{object:'png',extra:'2,1,2',x:'72'})]);e.download=download.suggestedFilename();const path=join(out,locale+'-png-repeat.zip');await download.saveAs(path);e.result=oracle('check',path);e.phase='complete';}catch(error){e.error=String(error).slice(0,2000)}finally{verdicts.push({step:locale+': repeated PNG export',pass:e.phase==='complete'&&e.error===''&&e.opened,evidence:e});try{consoleVerdict(locale+' repeated PNG export',pane)}finally{await pane.context.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
