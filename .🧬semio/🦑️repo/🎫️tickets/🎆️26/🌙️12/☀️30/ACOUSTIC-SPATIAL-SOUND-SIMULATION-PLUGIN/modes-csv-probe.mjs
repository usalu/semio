import {readLedger,waitLedger} from "./ledger-test-utils.mjs";
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname} from 'node:path';
import assert from 'node:assert/strict';
import {csvParse} from 'd3-dsv';
process.env.PLAYWRIGHT_BROWSERS_PATH=resolve(process.cwd(),'.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright');
const {chromium,webkit,firefox}=await import('playwright');
const root=resolve(process.argv[2]||'✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic');
const server=createServer(async(req,res)=>{try{const u=new URL(req.url,'http://localhost'),p=resolve(root,'.'+decodeURIComponent(u.pathname==='/'?'/index.html':u.pathname));if(!p.startsWith(root+'/'))throw Error();res.setHeader('content-type',{'.html':'text/html','.mjs':'text/javascript','.js':'text/javascript','.json':'application/json','.css':'text/css'}[extname(p)]||'application/octet-stream');res.end(await readFile(p))}catch{res.statusCode=404;res.end()}});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
try {
 const launchers={chromium,webkit,firefox};
 const names=process.env.ACOUSTIC_TEST_BROWSER?[process.env.ACOUSTIC_TEST_BROWSER]:['chromium','webkit'];
 for(const name of names) {
  const type=launchers[name];assert.ok(type);
  const browser=await type.launch(name==='chromium'?{channel:'chromium',headless:true}:{headless:true});
  try {
   for (const locale of ['en','de']) {
   const context=await browser.newContext({locale,acceptDownloads:true}),page=await context.newPage(),errors=[];
   page.setDefaultTimeout(12000);page.on('pageerror', e=>errors.push(e.message));
   await page.goto('http://127.0.0.1:'+server.address().port+'/');
   const panel=page.locator('[data-room-modes]');await panel.waitFor();
   const dimension=async(axis,value)=>{
    const before=await readLedger(page),input=page.locator('[data-path="room.'+axis+'"]');
    await input.fill(String(value));await input.dispatchEvent('change');
    await waitLedger(page,record=>record?.revision>(before?.revision??0),'room dimension');
    await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent));
   };
   const ceiling=async(value)=>{const input=panel.locator('[data-mode-ceiling]');await input.fill(String(value));await input.dispatchEvent('change')};
   const download=async()=>{
    const promise=page.waitForEvent('download');await panel.locator('[data-action="modes-csv"]').click();
    const file=await promise;assert.equal(file.suggestedFilename(),'semio-acoustic-room-modes.csv');
    try { return csvParse(await readFile(await file.path(),'utf8')); } finally { await file.delete(); }
   };
   for(const axis of ['width','depth','height'])await dimension(axis,6);
   await ceiling(50);const limited=await download();
   assert.deepEqual(limited.columns,['ceiling_hz','truncated','index_x','index_y','index_z','kind','frequency_hz']);
   assert.ok(limited.length>=3);assert.ok(limited.every(row=>row.ceiling_hz==='50'&&row.truncated==='false'&&Number(row.frequency_hz)<=50));
   const ties=limited.filter(row=>[['0','0','1'],['0','1','0'],['1','0','0']].some(ids=>ids.join(',')===[row.index_x,row.index_y,row.index_z].join(',')));
   assert.equal(ties.length,3);assert.equal(new Set(ties.map(row=>row.frequency_hz)).size,1);
   await ceiling(500);const full=await download();assert.equal(full.length,64);assert.ok(full.every(row=>row.ceiling_hz==='500'&&row.truncated==='true'));
   for(const kind of ['source','receiver']) for(const axis of ['x','y','z']) {
    const before=await readLedger(page),input=page.locator('[data-path="'+kind+'.position.'+axis+'"]');
    await input.fill(kind==='source'?'0.4':'0.6');await input.dispatchEvent('change');
    await waitLedger(page,record=>record?.revision>(before?.revision??0),'point position');
    await page.waitForFunction(()=>!/Saving room|Raumänderung wird gespeichert/.test(document.querySelector('.topbar [role=status]').textContent));
   }
   for(const axis of ['width','depth','height'])await dimension(axis,1);
   await ceiling(50);const empty=await download();assert.equal(empty.length,1);assert.deepEqual(Object.values(empty[0]),['50','false','','','','','']);
   assert.deepEqual(errors,[]);console.log(JSON.stringify({browser:name,locale,result:'pass'}));await context.close();
   }
  } finally {await browser.close()}
 }
} finally {server.close()}
