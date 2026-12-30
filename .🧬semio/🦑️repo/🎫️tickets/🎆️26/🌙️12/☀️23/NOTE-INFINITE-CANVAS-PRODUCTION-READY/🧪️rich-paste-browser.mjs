import { createServer } from 'vite';
import { chromium, firefox, webkit } from 'playwright';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️rich-paste-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-rich-paste'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const engines={chromium,firefox,webkit},selected=process.env.NOTE_PREVIEW_ENGINE??'chromium',engine=engines[selected];if(!engine)throw Error('Unknown engine '+selected);if(!existsSync(engine.executablePath()))throw Error('Browser not installed: '+selected);
const temp=path.join(ticket,'🗑️generated','browser-tmp');await mkdir(temp,{recursive:true});process.env.TMPDIR=temp;const isolatedRoot=selected==='firefox'&&process.platform==='darwin'?await mkdtemp(path.join(temp,'firefox-')):undefined;const isolatedHome=isolatedRoot?path.join(isolatedRoot,'home'):undefined;if(isolatedHome)await mkdir(isolatedHome);
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});console.log(JSON.stringify({engine:selected}));
async function open(){const context=await browser.newContext(selected==='chromium'?{permissions:['clipboard-read','clipboard-write']}:{}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));await page.goto(base,{waitUntil:'networkidle',timeout:45000});const editor=page.getByRole('textbox');await editor.waitFor();await editor.evaluate(e=>{globalThis.pasteTrusted=[];e.addEventListener('paste',event=>globalThis.pasteTrusted.push(event.isTrusted));const text=e.querySelector('div').firstChild,r=document.createRange(),selection=window.getSelection();r.setStart(text,1);r.setEnd(text,2);selection.removeAllRanges();selection.addRange(r);e.focus()});return {context,page,editor,errors}}
async function paste(page,html,text){await page.evaluate(async({html,text})=>navigator.clipboard.write([new ClipboardItem({'text/html':new Blob([html],{type:'text/html'}),'text/plain':new Blob([text],{type:'text/plain'})})]),{html,text});await page.keyboard.press(process.platform==='darwin'?'Meta+v':'Control+v');await page.waitForTimeout(100)}
{
 const {context,page,editor,errors}=await open();await paste(page,'<strong>bold</strong>','bold');assert.equal(await editor.textContent(),'aboldc');assert.deepEqual(await page.evaluate(()=>globalThis.pasteTrusted),[true]);await page.keyboard.press(process.platform==='darwin'?'Meta+z':'Control+z');await page.waitForTimeout(100);assert.equal(await editor.textContent(),'abc','native undo');assert.deepEqual(errors,[]);console.log(JSON.stringify({case:'selected-range-and-trusted-undo',text:'aboldc',undone:'abc',trusted:true}));await context.close();
}
{
 const {context,page,editor,errors}=await open();await paste(page,'<p>One</p><p><strong>Two</strong></p>','One\nTwo');await page.keyboard.press(process.platform==='darwin'?'Meta+Enter':'Control+Enter');const paragraphs=await page.evaluate(()=>globalThis.pasteCommitted);console.log(JSON.stringify({case:'multiline-commit',paragraphs,html:await editor.innerHTML()}));assert.deepEqual(paragraphs?.map(p=>p.runs.map(r=>r.text).join('')),['aOne','Twoc']);assert(paragraphs[1].runs.some(r=>r.bold&&r.text==='Two'));assert.deepEqual(errors,[]);await context.close();
}
{
 const {context,page,editor,errors}=await open();await paste(page,'<a href="javascript:alert(1)">link</a>','link');assert.equal(await editor.locator('a').count(),0);assert.equal(await editor.textContent(),'alinkc');assert.deepEqual(errors,[]);console.log(JSON.stringify({case:'unsafe-link',text:'alinkc',links:0}));await context.close();
}
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync('/bin/chmod',['-R','-P','-N',isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
