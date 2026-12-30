import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,out,reveal,runSteps,session,uiControl,verdicts} from './journey-kit.ts';
const script=join(import.meta.dir,'paced-export-journey-oracle.py');
function oracle(mode:string,path:string){const r=Bun.spawnSync([...python,script,mode,path],{stdout:'pipe',stderr:'pipe'});if(r.exitCode!==0)throw Error('oracle: '+r.stderr.toString().slice(-2000));return JSON.parse(r.stdout.toString());}
async function run(browser:Browser,locale:'en'|'de'){
 const fixture=join(out, locale + '-paced-input.pdf'),pane=await session(browser,locale==='en'?'en-US':'de-DE','paced-export-'+locale);
 const e={phase:'fixture',error:'',fixture:null as unknown,opened:false,textName:'',text:null as unknown,imageName:'',images:null as unknown};
 try{e.fixture=oracle('fixture',fixture);const opened=await pane.open(fixture);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error('open not confirmed');e.opened=true;await pane.showTab('pdf.object');
 e.phase='text';if(!await reveal(pane.page,'pdf.object','[id$="/pdf-export-text"], [data-ui-node-key="pdf-export-text"]'))throw Error('text control missing');const textControl=await uiControl(pane.page,'pdf-export-text');const [textDownload]=await Promise.all([pane.page.waitForEvent('download',{timeout:90000}),textControl.click()]);e.textName=textDownload.suggestedFilename();const textPath=join(out,locale+'-paced.txt');await textDownload.saveAs(textPath);e.text=oracle('text',textPath);
 e.phase='images';if(!await reveal(pane.page,'pdf.object','[id$="/pdf-export-images"], [data-ui-node-key="pdf-export-images"]'))throw Error('image control missing');const imageControl=await uiControl(pane.page,'pdf-export-images');const [imageDownload]=await Promise.all([pane.page.waitForEvent('download',{timeout:90000}),imageControl.click()]);e.imageName=imageDownload.suggestedFilename();const imagePath=join(out,locale+'-paced.zip');await imageDownload.saveAs(imagePath);e.images=oracle('zip',imagePath);e.phase='complete';
 }catch(error){e.error=String(error).slice(0,2000)}finally{const pass=e.phase==='complete'&&e.error===''&&e.opened&&e.textName==='document.txt'&&e.imageName===(locale==='en'?'images.zip':'bilder.zip');verdicts.push({step:locale+': paced text and image exports',pass,evidence:e});try{consoleVerdict(locale+' paced export',pane)}finally{await pane.context.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
