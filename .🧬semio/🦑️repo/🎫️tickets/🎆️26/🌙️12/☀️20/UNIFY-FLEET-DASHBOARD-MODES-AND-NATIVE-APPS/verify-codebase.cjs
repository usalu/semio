const {chromium}=require('playwright');
const fs=require('node:fs'),path=require('node:path');
const assert=require('node:assert/strict');
const Ajv=require('ajv');
(async()=>{
 const browser=await chromium.launch({channel:'chrome'});
 let step='initial';
 try {
 const url='http://127.0.0.1:7820/';
 const page=await browser.newPage({viewport:{width:1512,height:945},locale:'en'});
 const errors=[];
 page.on('pageerror',()=>errors.push(true));
 page.setDefaultTimeout(45000);
 const token=fs.readFileSync('.cache/dashboard/access','utf8').trim();
 const response=await page.request.get(url+'api/codebase');
 assert.equal(response.status(),401);
 step='schema';
 const live=await page.request.get(url+'api/codebase',{headers:{authorization:'Bearer '+token},timeout:50000});
 assert(live.ok());assert.equal(live.headers()['cache-control'],'no-store');
 const model=await live.json();
 const valid=new Ajv({strict:false}).compile(JSON.parse(fs.readFileSync(path.join(process.env.CONSOLE_DIR,'contract.json'))));
 if(!valid(model)){console.log(valid.errors.slice(0,5).map(e=>[e.keyword,e.instancePath]));throw Error()}
 console.log('Verified schema, unauthorized and no-store',model.projects.length,model.builds.workers.length,model.builds.timings.length,model.builds.artifacts.length);
 step='authenticated';
 await page.goto(url);
 await page.evaluate(key=>sessionStorage.setItem('fleet-token',key),token);
 await page.reload();
 await page.locator('[data-view="codebase"]').click();
 await page.locator('[data-cb-tab="packages"]').click();
 const grid=page.locator('[data-grid=packages]');
 step='sort';
 await grid.locator('[data-sort=cbName]').click();
 await grid.locator('[data-sort=cbName]').click();
 assert.equal(await grid.locator('[aria-sort=descending]').count(),1);
 await page.locator('[data-cb-page="1"]').click();
 await page.locator('[data-cb-page="-1"]').click();
 step='evidence';
 await grid.locator('[data-cb-inspect]').first().click({button:'right'});
 await page.getByRole('menuitem',{name:'Inspect',exact:true}).click();
 await page.locator('.cbProof').first().waitFor();
 await page.locator('[data-cb-close]').click();
 const before=await page.locator('#cbFilters span').innerText();await page.locator('#cbFilters input').fill('dashboard');
 await page.waitForFunction(before=>document.querySelector('#cbFilters span')?.innerText!==before&&document.querySelector('#cbFilters input')?.value==='dashboard',before);
 for (const section of ['builds','cbHealth','timings','caches','artifacts','tickets','goals','issues']){
   step=section;
   await page.locator('[data-cb-tab='+section+']').click();
   await page.locator('[data-grid='+section+'] [data-cb-inspect]').first().click();
   await page.locator('#cbInspector').waitFor();
   if(section==='timings')await page.locator('.cbPhase').first().waitFor();
   if(section==='builds'){assert(await page.locator('.cbTimeline ol li').count()>0);await page.locator('.cbTimeline summary').click();await page.locator('[data-cb-package]').first().waitFor();}
 }
 step='mobile';
 await page.setViewportSize({width:390,height:844});
 await page.locator('#language').selectOption('de');
 assert.equal(await page.locator('[data-view=codebase]').innerText(),'Codebasis');
 assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
 assert.equal(errors.length,0);
 console.log('Verified sorting, paging, menus, phases, evidence, work, mobile width and German');
 } catch(e){console.error('failure',step,e.name);process.exitCode=1}
 finally{await browser.close()}
})();
