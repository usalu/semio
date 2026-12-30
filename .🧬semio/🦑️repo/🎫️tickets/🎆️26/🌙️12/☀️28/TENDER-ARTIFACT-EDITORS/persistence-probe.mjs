import {chromium} from 'playwright';
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {basename,join} from 'node:path';
import {fileURLToPath} from 'node:url';
const dir=fileURLToPath(new URL('./persistence-site/',import.meta.url));
const server=createServer(async(req,res)=>{try {const name=basename(new URL(req.url,'http://x').pathname)||'index.html'; const type={html:'text/html',js:'application/javascript',css:'text/css',svg:'image/svg+xml',json:'application/json',webmanifest:'application/manifest+json'}[name.split('.').at(-1)]; res.setHeader('content-type',type);res.end(await readFile(join(dir,name)));}catch{res.writeHead(404).end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));const url=`http://127.0.0.1:${server.address().port}`;const browser=await chromium.launch({channel:'chrome',headless:true});try{
 const ctx=await browser.newContext({locale:'en-GB'}); const a=await ctx.newPage();await a.goto(url);await a.locator('[data-cell="1"]').first().waitFor();const b=await ctx.newPage();await b.goto(url);await b.locator('[data-cell="1"]').first().waitFor();
 await a.locator('[data-cell="1"]').first().fill('123.5'); console.log('draft before',await a.evaluate(()=>JSON.stringify(sessionStorage)));
 await b.locator('[data-action="row-1"]').first().click();await b.locator('[name=title]').fill('changed elsewhere');await b.locator('form button[type=submit]').click();await b.getByText('changed elsewhere',{exact:true}).waitFor();
 await a.reload();await a.locator('[data-cell="1"]').first().waitFor();await a.waitForTimeout(300);console.log('after reload value',await a.locator('[data-cell="1"]').first().inputValue());console.log('toast',await a.locator('#toast').innerText());console.log('draft after',await a.evaluate(()=>JSON.stringify(sessionStorage)));
 const c=a.locator('[data-cell="1"]').first();await c.fill('12x');await c.press('Tab');await a.waitForTimeout(100);console.log('invalid after blur',await c.inputValue(),await a.evaluate(()=>JSON.stringify(sessionStorage)));console.log('invalid toast',await a.locator('#toast').innerText());
}finally{await browser.close();server.close()}
