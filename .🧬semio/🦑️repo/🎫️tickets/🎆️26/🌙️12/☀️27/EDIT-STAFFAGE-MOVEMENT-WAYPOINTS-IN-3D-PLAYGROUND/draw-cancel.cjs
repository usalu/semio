const { chromium, webkit }=require('playwright');
const assert=require('node:assert/strict');
const origin=process.argv[2]||process.env.STAFFAGE_PROBE_ORIGIN||'http://127.0.0.1:18820';
(async()=>{for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]){const browser=await engine.launch({headless:true,...options});try{for(const width of [390,768]){const context=await browser.newContext({viewport:{width,height:900},hasTouch:true,isMobile:true});const page=await context.newPage();try{
 await page.goto(`${origin}/#/playground/plan?p=city-car~2`); await page.getByRole('button',{name:'Use the linked composition'}).click();
 await page.locator('[data-placement="url-0"]:visible').first().click(); await page.getByRole('link',{name:'3D',exact:true}).click();
 await page.waitForFunction(()=>document.querySelector('[data-model-playground]')?.getAttribute('data-state')==='ready',null,{timeout:90000});
 const actions=page.getByRole('button',{name:'Placement actions',exact:true}); await actions.click(); await page.getByRole('menuitem',{name:'Draw path',exact:true}).click();
 const surface=page.getByRole('group',{name:'Draw path on 3D ground'}); await surface.scrollIntoViewIfNeeded(); const rect=await surface.boundingBox(); assert(rect);
 const x=rect.x+rect.width*.45,y=rect.y+rect.height*.55,x2=rect.x+rect.width*.62,y2=rect.y+rect.height*.58;
 if(engine.name()==='chromium'){
  const cdp=await context.newCDPSession(page); const a={x,y,id:71},b={x:x2,y:y2,id:72};
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[a]}); await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...a,x:x+30}]}); await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[a]}); await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[a,b]}); await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[a]}); await cdp.send('Input.dispatchTouchEvent',{type:'touchCancel',touchPoints:[]}); await cdp.detach();
 }else{
  await page.evaluate(({x,y,x2,y2})=>{const el=document.querySelector('[data-model-draw]'); const original=HTMLElement.prototype.setPointerCapture,has=HTMLElement.prototype.hasPointerCapture,release=HTMLElement.prototype.releasePointerCapture; HTMLElement.prototype.setPointerCapture=()=>{};HTMLElement.prototype.hasPointerCapture=()=>false;HTMLElement.prototype.releasePointerCapture=()=>{}; const send=(type,id,px,py)=>el.dispatchEvent(new PointerEvent(type,{bubbles:true,cancelable:true,pointerType:'touch',pointerId:id,isPrimary:id===71,button:0,buttons:type==='pointerup'||type==='pointercancel'?0:1,clientX:px,clientY:py})); send('pointerdown',71,x,y);send('pointermove',71,x+30,y);send('pointerup',71,x+30,y);send('pointerdown',71,x,y);send('pointerdown',72,x2,y2);send('pointerup',71,x,y);send('pointerup',72,x2,y2);send('pointerdown',71,x,y);send('pointercancel',71,x,y); HTMLElement.prototype.setPointerCapture=original;HTMLElement.prototype.hasPointerCapture=has;HTMLElement.prototype.releasePointerCapture=release;},{x,y,x2,y2});
 }
 assert.equal(await page.getByLabel('Waypoint 1 X').count(),0);
 await surface.tap({position:{x:rect.width*.45,y:rect.height*.55}}); await page.getByLabel('Waypoint 1 X').waitFor({timeout:30000});
 await page.getByRole('button',{name:'Cancel drawing',exact:true}).click(); await surface.waitFor({state:'detached'});
 await page.waitForFunction(()=>document.activeElement?.getAttribute('aria-label')==='Placement actions');
 console.log(`${engine.name()} ${width}: ${engine.name()==='chromium'?'CDP touch':'synthetic pointer'} drag, multitouch and cancel add nothing; later tap and touch exit pass`);
}finally{await context.close()}}}finally{await browser.close()}}})().catch(error=>{console.error(error);process.exitCode=1});
