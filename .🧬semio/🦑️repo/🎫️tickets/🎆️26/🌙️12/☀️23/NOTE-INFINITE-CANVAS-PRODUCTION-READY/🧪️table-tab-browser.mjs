import { createServer } from 'vite';
import { chromium, firefox, webkit } from 'playwright';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️table-tab-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-table-tab'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const engines={chromium,firefox,webkit},selected=process.env.NOTE_PREVIEW_ENGINE??'chromium',engine=engines[selected];if(!engine)throw Error('Unknown engine '+selected);if(!existsSync(engine.executablePath()))throw Error('Browser not installed: '+selected);
const temp=path.join(ticket,'🗑️generated','browser-tmp');await mkdir(temp,{recursive:true});process.env.TMPDIR=temp;const isolatedRoot=selected==='firefox'&&process.platform==='darwin'?await mkdtemp(path.join(temp,'firefox-')):undefined;const isolatedHome=isolatedRoot?path.join(isolatedRoot,'home'):undefined;if(isolatedHome)await mkdir(isolatedHome);
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});console.log(JSON.stringify({engine:selected}));
for(const [mode,key,expected] of [['first','Shift+Tab','before'],['last','Tab','after']]){const context=await browser.newContext(),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(String(e)));await page.goto(base+'?mode='+mode,{waitUntil:'networkidle',timeout:45000});const input=page.getByRole('textbox');await input.waitFor();assert(await input.evaluate(e=>document.activeElement===e));await input.fill('changed');await page.keyboard.press(key);assert.equal(await page.evaluate(()=>document.activeElement.id),expected);assert.deepEqual(await page.evaluate(()=>globalThis.tableCommits),[{value:'changed',next:null}]);assert.deepEqual(errors,[]);console.log(JSON.stringify({mode,key,focused:expected,commit:'changed'}));await context.close()}
{const context=await browser.newContext(),page=await context.newPage();await page.goto(base+'?mode=interior',{waitUntil:'networkidle',timeout:45000});await page.getByRole('textbox').fill('inside');await page.keyboard.press('Tab');assert.deepEqual(await page.evaluate(()=>globalThis.tableCommits),[{value:'inside',next:{row:0,col:1}}]);console.log(JSON.stringify({mode:'interior',next:{row:0,col:1}}));await context.close()}
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync('/bin/chmod',['-R','-P','-N',isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
