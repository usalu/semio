import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]??'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{for(const [family,type] of Object.entries({chromium,webkit})){
 const browser=await type.launch(family==='chromium'?{channel:'chromium',headless:true}:{headless:true});
 for(const lang of ['en','de']){
  const context=await browser.newContext({locale:lang,viewport:{width:320,height:720}}),page=await context.newPage(),errors=[];
  page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.address().port+'/');
  await page.locator('[data-action="reference-capture"]').click();
  const panel=page.locator('section.analysis-card').filter({has:page.locator('[data-action="reference-capture"]')}),table=panel.locator('.band-table');
  const data=await table.evaluate(el=>({width:el.clientWidth,scrollWidth:el.scrollWidth,tabindex:el.getAttribute('tabindex'),role:el.getAttribute('role'),name:el.getAttribute('aria-label')}));
  console.log(JSON.stringify({family,lang,data}));  assert.deepEqual(errors,[]);await context.close();
 }await browser.close();
}}finally{server.close()}
