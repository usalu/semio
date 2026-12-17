import {chromium} from "playwright";
import {strict as assert} from "node:assert";
import {join} from "node:path";
const browser=await chromium.launch({channel:'chrome'});
const base=process.argv[2]??'http://127.0.0.1:6072/';
try{
 for(const [width,height] of [[1280,590],[390,844],[1440,900]]){
  const page=await browser.newPage({locale:'en-US',viewport:{width,height}});
  const failures=[];
  page.on('pageerror',err=>failures.push(err.message));
  let go;
  const wait=new Promise(resolve=>go=resolve);
  let asked=0;
  await page.route('**/*',async r=>{
    if(/staffage-asset|\/🔣️?(?:\.json)?-.*\.js/.test(decodeURIComponent(r.request().url()))){asked++;await wait}
    await r.continue().catch(()=>{});
  });
  const start=Date.now();
  await page.goto(base,{waitUntil:"domcontentloaded"});
  await page.locator('[data-still="humans"] use').first().waitFor({state:'attached',timeout:15000});
  const result=await page.locator("[data-still]").evaluateAll(nodes=>nodes.map(el=>[el.dataset.still,el.getBBox().width,el.getBBox().height]));
  console.log(width,Date.now()-start,asked,JSON.stringify(result),failures);
  await page.screenshot({path:join(import.meta.dirname,"🗑️generated","first-"+width+".png")});
  assert.equal(new Set(result.map(([name])=>name)).size,width<500?10:11);
  assert.ok(result.every(([,w,h])=>w>0 && h>0));
  assert.equal(await page.getByText('Load this category',{exact:true}).count(),0);
  if(width>500) await page.waitForTimeout(500);
  assert.ok(width>500?asked>0:asked===0);
  assert.ok(asked<=4, "initial concurrent models "+asked);
  go();
  if(width>500){
   await page.waitForSelector('[data-placed] svg',{timeout:15000});
   await page.locator('[data-still="humans"]').first().waitFor({state:'hidden',timeout:15000});
   console.log("animated",width,asked);
  }
  assert.deepEqual(failures,[]);
  await page.close();
 }
} finally{await browser.close()}
