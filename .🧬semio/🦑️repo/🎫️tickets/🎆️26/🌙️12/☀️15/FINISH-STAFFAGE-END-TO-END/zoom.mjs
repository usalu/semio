import {chromium} from "playwright";
import assert from "node:assert/strict";
import {join} from "node:path";
const browser=await chromium.launch({channel:"chrome"});
const base=process.argv[2]??'http://127.0.0.1:6072/';
const page=await browser.newPage({hasTouch:true,locale:"en-US",viewport:{width:1280,height:720}});
const errors=[];
page.on("pageerror",e=>errors.push(e.message));
const client=await page.context().newCDPSession(page);
page.setDefaultTimeout(13000);
async function test(stage,art){
 await art.waitFor({state:'visible'});
 await page.waitForTimeout(600);
 const rect=await stage.boundingBox();
 const x=Math.round(rect.x+rect.width*.4), y=Math.round(rect.y+rect.height*.42);
 const size=async()=>Math.round((await art.boundingBox()).width);
 const a=await size();
 console.log(page.url(),rect,a);
 await page.mouse.move(x,y);
 await page.mouse.wheel(0,-520);
 await page.waitForTimeout(600);
 const b=await size();
 console.log("wheel",b,page.url());
 assert.ok(b>a+2);
 const send=(type,d)=>client.send('Input.dispatchTouchEvent',{type,touchPoints:d?[{x:x-d,y,id:1},{x:x+d,y,id:2}]:[]});
 await send("touchStart",25);
 for(const d of [29,35,48,55]){await send("touchMove",d); await page.waitForTimeout(80)}
 await send("touchEnd",0);
 await page.waitForTimeout(450);
 const c=await size();
 console.log("pinch",c,page.url());
 assert.ok(c>b+2);
 let px=x, py=y;
 if(page.url().includes('playground')){
  const hit=await page.evaluate(([x,y])=>document.elementFromPoint(x,y)?.closest('[data-placement]')?.getAttribute('data-placement'),[x,y]);
  if(hit){
   const placed=page.locator('[data-placement="'+hit+'"]:visible').first();
   const pos=()=>placed.evaluate(e=>[e.dataset.xM,e.dataset.zM]);
   const old=await pos();
   await page.mouse.move(x,y);await page.mouse.down();await page.mouse.move(x-50,y-35,{steps:5});await page.mouse.up();
   await page.waitForTimeout(300);
   console.log("placement",old,await pos());
   assert.notDeepEqual(await pos(),old);
  }
  const empty=await stage.evaluate(e=>{
   const r=e.getBoundingClientRect();
   for(let i=8;i<r.width;i+=12)for(let j=8;j<r.height;j+=12){
    const target=document.elementFromPoint(r.left+i,r.top+j);
    if(e.contains(target)&&!target.closest('[data-placement]'))return [r.left+i,r.top+j];
   }
  });
  console.log("empty",empty);
  if(!empty){assert.ok(hit);return}
  [px,py]=empty;
 }
 const from=await art.boundingBox();
 await page.mouse.move(px,py);await page.mouse.down();await page.mouse.move(px-50,py-35,{steps:5});await page.mouse.up();
 await page.waitForTimeout(350);
 const to=await art.boundingBox();
 console.log("drag",from.x,to.x,from.y,to.y);
 assert.ok(Math.abs(from.x-to.x)>10 || Math.abs(from.y-to.y)>10);
}
try{
 await page.goto(base+"#/houses/slope-cantilever-house");
 await page.getByRole("button",{name:"Pause",exact:true}).first().click();
 await page.getByText("Cellar plan",{exact:true}).first().click();
 const drawing=page.locator('[data-drawing="cellar-plan"]');
 await drawing.waitFor({state:"visible"});
 const before=await drawing.evaluate(el=>el.getBoundingClientRect().width);
 await page.getByRole("button",{name:"Zoom in",exact:true}).first().click();
 await page.waitForTimeout(300);
 const after=await drawing.evaluate(el=>el.getBoundingClientRect().width);
 console.log("Cellar plan",before,after);
 assert.ok(after>before*1.1);
 await test(page.locator('[data-zoom]:visible').first(),drawing);
 await page.getByRole("button",{name:"Fit",exact:true}).first().click();
 await page.getByText("Plan (top view)",{exact:true}).first().click();
 await test(page.locator('[data-zoom]:visible').first(),page.locator('[data-zoom] [data-viewpoint="plan"][data-staffage-figure]:visible').first());
 await page.getByRole("button",{name:"Add to playground",exact:true}).click();
 await page.getByRole("link",{name:"Playground",exact:true}).first().click();
 await page.locator('[data-tab="plan"]').first().click();
 await test(page.locator('[data-stage="plan"] [role="region"]').first(),page.locator('[data-stage="plan"] [data-metre-px]').first());
 assert.deepEqual(errors,[]);
 console.log("Passed");
}finally{
 console.log(errors);
 await page.screenshot({path:join(import.meta.dirname,"🗑️generated","zoom.png")}).catch(()=>{});
 await browser.close();
}
