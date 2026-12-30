const {chromium}=require('playwright');
const assert=require('node:assert/strict');
const fs=require('node:fs');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 try{
  const page=await browser.newPage({locale:'en',viewport:{width:1500,height:910}});
  const failures=[];
  page.on('pageerror',e=>failures.push(e.name));
  await page.addInitScript(key=>sessionStorage.setItem('fleet-token',key),fs.readFileSync('.cache/dashboard/access','utf8').trim());
  await page.goto('http://127.0.0.1:7820/#view=codebase');
  await page.locator('[data-ov-worker]').first().waitFor({timeout:80000});
  const result=await page.evaluate(()=>{
    const workers=cbWorkModel(cbData,[],Date.now());
    const live=workers.find(w=>w.activities.some(a=>a.kind==='prompt'));
    const button=[...document.querySelectorAll('[data-ov-worker]')].find(b=>b.dataset.ovWorker===live?.id);
    button?.click();
    return {workers:workers.length,editing:workers.filter(w=>w.activities.some(a=>a.kind==='editing')).length,prompts:workers.filter(w=>w.activities.some(a=>a.kind==='prompt')).length,replicas:workers.filter(w=>w.replicaStage).length,matched:!!button};
  });
  console.log(result);
  assert(result.workers>1 && result.matched);
  await page.locator('.ovDetail .ovActivityList').waitFor();
  assert.equal(failures.length,0);
  console.log('Live codebase activity inspector passed');
 }finally{await browser.close()}
})().catch(err=>{console.error(err.name);process.exitCode=1});
