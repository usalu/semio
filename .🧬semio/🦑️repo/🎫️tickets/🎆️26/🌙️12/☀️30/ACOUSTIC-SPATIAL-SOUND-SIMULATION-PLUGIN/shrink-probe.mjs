import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit}=await import('playwright');
const root=resolve(process.argv[2]||'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.json':'application/json','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try{const browser=await chromium.launch({channel:'chromium',headless:true});try{const context=await browser.newContext({locale:'en'}),page=await context.newPage();await page.goto('http://127.0.0.1:'+server.address().port+'/');const input=page.locator('[data-path="room.width"]');await input.fill('3');await input.dispatchEvent('change');try{const record=await waitLedger(page,x=>x?.revision>0,'shrink width');console.log(JSON.stringify({result:'committed',record}));}catch(e){console.log(JSON.stringify({result:'rejected',ui:await input.inputValue(),status:await page.locator('.topbar [role=status]').innerText(),error:String(e)}))}await context.close()}finally{await browser.close()}}finally{server.close()}
