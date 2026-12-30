const { chromium, webkit } = require('playwright');
const assert = require('node:assert/strict');
const origin=process.argv[2] || process.env.STAFFAGE_PROBE_ORIGIN || 'http://127.0.0.1:18843';
(async()=>{
 for(const [engine, options] of [[chromium,{channel:'chrome'}],[webkit,{}]]) {
  const browser=await engine.launch({headless:true,...options});
  try { for(const width of [390,768]) {
   const context=await browser.newContext({viewport:{width,height:900},hasTouch:true,isMobile:true});
   const page=await context.newPage();
   try {
    await page.goto(`${origin}/#/playground/plan?p=city-car~2`);
    await page.getByRole('button',{name:'Use the linked composition'}).click();
    await page.locator('[data-placement="url-0"]:visible').first().click();
    await page.getByRole('button',{name:'Add waypoint',exact:true}).click();
    await page.getByRole('link',{name:'3D',exact:true}).click();
    await page.waitForFunction(()=>document.querySelector('[data-model-playground]')?.getAttribute('data-state')==='ready',null,{timeout:90000});
    const handle=page.locator('[data-model-waypoint="0"]:visible').first(); await handle.waitFor({timeout:30000});
    const hx=Number(await page.getByLabel('Waypoint 1 X').inputValue()), hz=Number(await page.getByLabel('Waypoint 1 Z').inputValue());
    const box=await handle.boundingBox(), canvas=await page.locator('[data-model-canvas]').boundingBox(); assert(box&&canvas);
    const x=box.x+box.width/2,y=box.y+box.height/2, bx=canvas.x+Math.min(canvas.width-15,Math.max(15,canvas.width*0.12)), by=canvas.y+Math.min(canvas.height-15,Math.max(15,canvas.height*0.15));
    if(engine.name()==='chromium') {
     const cdp=await context.newCDPSession(page);
     const first={x,y,id:71},second={x:bx,y:by,id:72};
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[first]});
     await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[first,second]});
     await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{...first,x:x+25},{...second,x:bx-15}]});
     await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
     await cdp.detach();
    } else {
     await page.evaluate(({x,y,bx,by})=>{
      const h=document.querySelector('[data-model-waypoint="0"]'), c=document.querySelector('[data-model-canvas]');
      const original=HTMLElement.prototype.setPointerCapture,has=HTMLElement.prototype.hasPointerCapture,release=HTMLElement.prototype.releasePointerCapture;
      HTMLElement.prototype.setPointerCapture=()=>{};HTMLElement.prototype.hasPointerCapture=()=>false;HTMLElement.prototype.releasePointerCapture=()=>{};
      const send=(el,type,id,px,py)=>el.dispatchEvent(new PointerEvent(type,{bubbles:true,cancelable:true,pointerType:'touch',pointerId:id,isPrimary:id===71,button:0,buttons:type==='pointerup'?0:1,clientX:px,clientY:py}));
      send(h,'pointerdown',71,x,y);send(c,'pointerdown',72,bx,by);send(h,'pointermove',71,x+25,y);send(c,'pointermove',72,bx-15,by);send(h,'pointerup',71,x+25,y);send(c,'pointerup',72,bx-15,by);
      HTMLElement.prototype.setPointerCapture=original;HTMLElement.prototype.hasPointerCapture=has;HTMLElement.prototype.releasePointerCapture=release;
     },{x,y,bx,by});
    }
    await page.waitForTimeout(300);
    assert.equal(Number(await page.getByLabel('Waypoint 1 X').inputValue()),hx);
    assert.equal(Number(await page.getByLabel('Waypoint 1 Z').inputValue()),hz);
    const after=await handle.boundingBox(), canvasAfter=await page.locator('[data-model-canvas]').boundingBox();
    assert(after && canvasAfter); const dx=(after.x-canvasAfter.x)-(box.x-canvas.x), dy=(after.y-canvasAfter.y)-(box.y-canvas.y);
    assert(Math.abs(dx)<1 && Math.abs(dy)<1, `camera changed during canceled mixed touch: ${JSON.stringify({dx,dy,box,after,canvas,canvasAfter})}`);
    console.log(`${engine.name()} ${width}: ${engine.name()==='chromium'?'CDP touch':'synthetic pointer'} mixed handle/canvas gesture canceled without route or camera change`);
   } finally { await context.close(); }
  } } finally { await browser.close(); }
 }
})().catch(error=>{console.error(error);process.exitCode=1});
