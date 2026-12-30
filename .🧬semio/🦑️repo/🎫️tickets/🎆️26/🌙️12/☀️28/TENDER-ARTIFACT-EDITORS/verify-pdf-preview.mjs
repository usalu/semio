import {createRequire} from 'node:module';
import {readFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {resolve,basename,extname} from 'node:path';
import assert from 'node:assert/strict';
const require=createRequire(resolve('test.mjs'));
const engine=process.env.TENDER_BROWSER||'chromium';const chromium=require('playwright')[engine];
const source=process.argv[2];
const server=createServer(async(req,res)=>{
 const path=basename(req.url.split('?')[0])||'index.html';
 res.setHeader('content-type',({'.css':'text/css','.js':'text/javascript','.html':'text/html','.svg':'image/svg+xml'})[extname(path)]||'application/octet-stream');
 try{res.end(await readFile(resolve(source,path)))}catch{res.writeHead(404).end()}
});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
const browser=await chromium.launch(engine==='chromium'?{channel:'chrome'}:{});
try{
 const page=await browser.newPage({locale:'en-GB'});
 page.setDefaultTimeout(8000);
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
 const {drawingFile,inspectDrawing}=await import(resolve('🧪️tests/pdf-preview.mjs'));
 const diagram=Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=","base64");
 await page.setInputFiles('#annexInput',[drawingFile,{name:'Detail.png',mimeType:'image/png',buffer:diagram}]);
 const screenshot=name=>page.screenshot({path:process.env.T+'/🗑️generated/shots/'+name+'.png'});
 const accessible=async()=>{
  await page.evaluate(await readFile(require.resolve('axe-core/axe.min.js'),'utf8'));
  const v=await page.evaluate(async()=>(await window.axe.run(document,{runOnly:{type:'tag',values:['wcag2a','wcag2aa','wcag21a','wcag21aa']}})).violations.map(v=>[v.id,v.nodes[0].target,v.nodes[0].failureSummary]));
  assert.deepEqual(v,[]);
 };
 try{
  await inspectDrawing(page,accessible,screenshot);
  await page.setViewportSize({width:360,height:720});
  await inspectDrawing(page,accessible,name=>screenshot(name+'-mobile'));
 }catch(e){
  console.log((await page.locator('#annexes').innerText()).slice(-900));
  await screenshot("pdf-failure");
  throw e;
 }
} finally {await browser.close();server.close()}
