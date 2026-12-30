import { createServer } from 'vite';
import { chromium, firefox, webkit } from 'playwright';
import { existsSync } from 'node:fs';
import { mkdir, mkdtemp, rm } from 'node:fs/promises';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root=process.cwd(),ticket=path.dirname(fileURLToPath(import.meta.url)),entry=path.join(ticket,'🧪️link-tab-browser.html');
const server=await createServer({configFile:false,root,cacheDir:path.join(ticket,'🗑️generated','vite-link-pointer'),logLevel:'error',server:{host:'127.0.0.1',port:0,watch:{ignored:'**/*'},fs:{allow:[root]}},optimizeDeps:{entries:[entry]}});
const engines={chromium,firefox,webkit},selected=process.env.NOTE_PREVIEW_ENGINE??'chromium',engine=engines[selected];if(!engine)throw Error('Unknown engine '+selected);if(!existsSync(engine.executablePath()))throw Error('Browser not installed: '+selected);
const temp=path.join(ticket,'🗑️generated','browser-tmp');await mkdir(temp,{recursive:true});process.env.TMPDIR=temp;const isolatedRoot=selected==='firefox'&&process.platform==='darwin'?await mkdtemp(path.join(temp,'firefox-')):undefined;const isolatedHome=isolatedRoot?path.join(isolatedRoot,'home'):undefined;if(isolatedHome)await mkdir(isolatedHome);
let browser;try{await server.listen();const base='http://127.0.0.1:'+server.httpServer.address().port+'/'+encodeURI(path.relative(root,entry).split(path.sep).join('/'));browser=await engine.launch({headless:true,...(selected==='chromium'?{args:['--disable-dev-shm-usage']}:{}),...(isolatedHome?{env:{...process.env,CFFIXED_USER_HOME:isolatedHome}}:{})});console.log(JSON.stringify({engine:selected}));



for(const target of ["raw","author"]){for(const modifier of ["Meta","Control"]){const context=await browser.newContext(),page=await context.newPage();await context.route("https://example.test/**",r=>r.fulfill({status:200,body:"ok"}));await page.goto(base+"?mode=author",{waitUntil:"networkidle",timeout:45000});if(target==="raw")await page.evaluate(()=>{let a=document.createElement("a");a.id="raw-link";a.href="https://example.test/first";a.target="_blank";a.textContent="Raw link";document.body.append(a)});const link=target==="raw"?page.locator("#raw-link"):page.getByRole("link",{name:"First link"});await link.waitFor();await link.evaluate(e=>{globalThis.events=[];for(const type of ["pointerdown","click"])e.addEventListener(type,ev=>setTimeout(()=>globalThis.events.push({type:ev.type,trusted:ev.isTrusted,prevented:ev.defaultPrevented,meta:ev.metaKey,ctrl:ev.ctrlKey,target:ev.target.tagName}),0))});const wait=context.waitForEvent("page",{timeout:3000}).catch(()=>null);await link.click({modifiers:[modifier]});const popup=await wait;if(popup)await popup.waitForURL("https://example.test/first");console.log(JSON.stringify({target,modifier,opened:!!popup,events:await page.evaluate(()=>globalThis.events)}));await context.close()}}
}finally{await browser?.close();await server.close();if(isolatedHome)execFileSync("/bin/chmod",["-R","-P","-N",isolatedHome]);if(isolatedRoot)await rm(isolatedRoot,{recursive:true,force:true})}
