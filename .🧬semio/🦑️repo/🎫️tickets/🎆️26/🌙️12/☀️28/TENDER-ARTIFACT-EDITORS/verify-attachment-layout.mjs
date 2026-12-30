import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {resolve,basename,extname} from 'node:path';
import assert from 'node:assert/strict';
const require=createRequire(resolve('test.mjs'));
const {chromium}=require('playwright');
const source=process.argv[2];
const server=createServer(async(req,res)=>{
 const path=basename(req.url.split('?')[0])||'index.html';
 res.setHeader('content-type',({'.css':'text/css','.js':'text/javascript','.html':'text/html','.svg':'image/svg+xml'})[extname(path)]||'application/octet-stream');
 try{res.end(await readFile(resolve(source,path)))}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
const browser=await chromium.launch({channel:'chrome'});
try{
 const page=await browser.newPage({locale:'en-GB'});
 page.setDefaultTimeout(5000);
 page.on('pageerror',console.error);
 page.on('console',m=>{if(m.type()==='error')console.error(m.text())});
 const click=key=>page.click('[data-action="'+key+'"]');
 await page.goto('http://127.0.0.1:'+server.address().port);
 await page.setInputFiles('#file',{name:'swiss.tendering',mimeType:'application/json',buffer:await readFile('🗿️artifacts/🧪️exchange/sia-basic.expected.json')});
 await click('separate');
 await click('export');
 await page.selectOption('#target','sia');
 await click('annexes');
 await page.waitForSelector('#annexInput:enabled');
 await page.setInputFiles('#annexInput',Array.from({length:15},(_,i)=>({name:'Section-'+i+'-Grundriss.txt',mimeType:'text/plain',buffer:Buffer.from('Details · Werkhof Zürich\nBauabschnitt '+i)})));
 await page.click('#annexNext');
 await page.locator('#annexList button').first().click();
 await page.waitForSelector('#annexPreview pre');
 for (const width of [1440,390,320]){
  await page.setViewportSize({width,height:width>500?900:750});
  await page.screenshot({path:process.env.T+'/🗑️generated/shots/annex-'+width+'.png'});
  const metrics=await page.locator('#annexes').evaluate(d=>[d.clientWidth,d.scrollWidth]);
  console.log(width,metrics);
  assert.ok(metrics[0]>=metrics[1]-1);
 }
 await page.click('#annexRemove');
 await page.waitForSelector('#annexInput:enabled');
 await page.click('#annexReset');
 await page.waitForSelector('#annexInput:enabled');
 assert.equal(await page.locator('#annexList button').count(),0);
} finally {await browser.close();server.close()}
