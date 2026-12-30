import type {Browser} from 'playwright';
import {join} from 'node:path';
import {python} from './command-python.ts';
import {consoleVerdict,firstPaperBounds,out,runSteps,session,verdicts} from './journey-kit.ts';
type Pane=Awaited<ReturnType<typeof session>>;
const script=join(import.meta.dir,'inherited-form-journey-oracle.py');
function oracle(...args:string[]){const result=Bun.spawnSync([...python,script,...args],{stdout:'pipe',stderr:'pipe'});if(result.exitCode!==0)throw Error('oracle: '+result.stderr.toString().slice(-2000));return JSON.parse(result.stdout.toString());}
async function select(pane:Pane,x:number,y:number,attempt=0):Promise<void>{
 if(attempt>3)throw Error('widget remains covered');const canvas=pane.page.locator('.semio-canvas-2d-host canvas').first();await canvas.waitFor({state:'visible',timeout:30000});const size = { width: 300, height: 300 };let paper=await canvas.evaluate(firstPaperBounds,size);for(let n=0;!paper&&n<50;n++){await pane.page.waitForTimeout(200);paper=await canvas.evaluate(firstPaperBounds,size)}if(!paper)throw Error('page bounds unavailable');
 const zoom=paper.zoom,point={x:paper.left+x*zoom,y:paper.top+y*zoom};
 const hit=await pane.page.evaluate(({x,y})=>{const e=document.elementFromPoint(x,y),rail=e?.closest('[data-slot="window-engagement-overlay"]:not([data-folded])');return {canvas:e?.matches('.semio-canvas-2d-host canvas')??false,fold:rail?.querySelector('[id$=".engagement.toggle"]')?.id}},point);
 if(hit.fold){await pane.page.locator('[id="'+hit.fold+'"]').click();return select(pane,x,y,attempt+1)}if(!hit.canvas)throw Error('widget covered');await pane.page.mouse.click(point.x,point.y);
}
async function locked(pane:Pane,locale:string){
 await select(pane,100,30);
 const row=pane.page.locator('[id="pdf.object"] [data-ui-node-key="pdf-object-field-value"], [id="pdf.object"] [id$="/pdf-object-field-value"]').first();
 await row.waitFor({state:'visible',timeout:30000});await pane.page.waitForFunction(()=>{const n=document.querySelector('[id="pdf.object"] [data-ui-node-key="pdf-object-field-value"], [id="pdf.object"] [id$="/pdf-object-field-value"]');return n?.textContent?.includes('Locked original')},null,{timeout:30000});
 const label=locale==='en'?'Field value (read only)':'Feldwert (schreibgeschützt)',text=await row.textContent();if(!text?.includes(label)||!text.includes('Locked original')||await row.locator('input,textarea,[contenteditable=true]').count())throw Error('read-only row missing or editable');return {identity:'p0:a0',label,value:'Locked original',editable:false};
}
async function editable(pane:Pane,locale:string,expected:string){
 await select(pane,100,90);const input=pane.page.locator('[id="pdf.object"]').getByRole('textbox',{name:locale==='en'?'Field value':'Feldwert',exact:true}).first();await input.waitFor({state:'visible',timeout:30000});
 await pane.page.waitForFunction((wanted)=>[...document.querySelectorAll('[id="pdf.object"] input, [id="pdf.object"] textarea')].some((e)=>(e as HTMLInputElement).value===wanted),expected,{timeout:30000});
 const value=await input.inputValue();if(value!==expected||await input.isDisabled())throw Error('editable sibling mismatch');return input;
}
async function run(browser:Browser,locale:'en'|'de'){
 const fixture=join(out, 'inherited-form-' + locale + '-input.pdf'),pane=await session(browser,locale==='en'?'en-US':'de-DE','inherited-form-'+locale);
 const e={phase:'fixture',error:'',fixture:null as unknown,readOnly:null as unknown,editable:null as unknown,saved:null as unknown,reopened:false,readOnlyAfter:null as unknown,editableAfter:null as unknown,resaved:null as unknown};
 try{e.fixture=oracle('create',fixture);const opened=await pane.open(fixture);if(!opened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error('open not confirmed');await pane.showTab('pdf.object');
 e.readOnly=await locked(pane,locale);const input=await editable(pane,locale,'Editable original');e.editable={identity:'p0:a1',initial:await input.inputValue(),editable:true};await input.fill('Edited sibling');await input.press('Tab');await locked(pane,locale);await editable(pane,locale,'Edited sibling');
 const first=await pane.save('inherited-form-'+locale+'.pdf');e.saved=oracle('check',first.path,'Edited sibling');
 const reopened=await pane.open(first.path);if(!reopened.notice.startsWith('shell.documentTransfer.file-opened|'))throw Error('reopen not confirmed');e.reopened=true;await pane.showTab('pdf.object');e.readOnlyAfter=await locked(pane,locale);const again=await editable(pane,locale,'Edited sibling');e.editableAfter={identity:'p0:a1',value:await again.inputValue(),editable:true};
 const second=await pane.save('inherited-form-'+locale+'-reopened.pdf');e.resaved=oracle('check',second.path,'Edited sibling');e.phase='complete';
 }catch(error){e.error=String(error).slice(0,2000)}finally{verdicts.push({step:locale+': inherited form flags save and reopen',pass:e.phase==='complete'&&e.error==='',evidence:e});try{consoleVerdict(locale+' inherited form',pane)}finally{await pane.context.close()}}
}
await runSteps(['en','de'],{en:b=>run(b,'en'),de:b=>run(b,'de')});
