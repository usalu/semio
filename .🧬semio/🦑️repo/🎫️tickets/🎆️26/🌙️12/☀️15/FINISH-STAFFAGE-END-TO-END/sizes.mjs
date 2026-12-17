import {chromium} from "playwright";
import {join} from "node:path";
import assert from "node:assert/strict";
const browser=await chromium.launch({channel:'chrome'});
const base=process.argv[2]??'http://127.0.0.1:6072/';
const out=join(import.meta.dirname,"🗑️generated");
const issues=[];
try{
 const page=await browser.newPage({locale:process.env.LANG_SITE??"en-US",colorScheme:process.env.LANG_SITE?"dark":"light",viewport:{width:800,height:609}});
 page.on('pageerror',err=>issues.push(err.message));
 page.setDefaultTimeout(16000);
 const scope=process.env.SCOPE?.split(",");
 if(!scope||scope.includes("home")){
 let go;
 const gate=new Promise(resolve=>go=resolve);
 await page.route('**/*',async r=>{
  if(/staffage-asset|\/🔣️?(?:\.json)?-.*\.js/.test(decodeURIComponent(r.request().url())))await gate;
  await r.continue().catch(()=>{});
 });
 await page.goto(base);
 await page.waitForSelector('[data-still] use',{state:'attached'});
 await page.waitForTimeout(500);
 await page.screenshot({path:join(out,"static.png")});
 go();
 if(await page.locator('[data-preview-slot]').count())await page.waitForSelector('[data-preview-slot] [data-placed] svg',{state:'attached'});
 await page.waitForTimeout(1800);
 await page.screenshot({path:join(out,"live.png")});
 }
 const all=[["home","",[[800,609],[691,609],[280,640],[320,568],[568,320],[640,480],[768,480],[820,1180],[1024,500],[1280,590],[1920,1080],[2560,720]]],["browse","all",[[280,640],[691,609],[1280,590]]],["category","animals",[[320,568],[768,609],[1366,768]]],["collections","collections",[[320,568],[691,609]]],["compare","compare",[[280,640],[768,480],[1024,500]]],["playground","playground/plan",[[568,320],[390,844],[691,609],[1440,900]]],["animal","animals/hedgehog",[[280,609],[691,609],[1024,500],[1920,1080]]]];
 for(const [name,path,sizes] of all){
  if(scope&&!scope.includes(name))continue;
  if(path){
   await page.setViewportSize({width:sizes[0][0],height:sizes[0][1]});
   await page.goto(base+'#/'+path);
   await page.locator("h1:visible").first().waitFor({state:'attached'});
  }
  for(const [width,height] of sizes){
   await page.setViewportSize({width,height});
   await page.waitForTimeout(400);
   const report=await page.evaluate(()=>{
    const problems=[];
    const visible=e=>e.checkVisibility() && e.getBoundingClientRect().width>0 && !e.closest('[inert],[aria-hidden=true]') && getComputedStyle(e).visibility!=="hidden";
    const fit=(e,p,label)=>{
     const b=e.getBoundingClientRect(),r=p.getBoundingClientRect();
     if(b.left<r.left-2||b.right>r.right+2)problems.push([label,e.textContent.slice(0,22),Math.round(b.left),Math.round(b.right)]);
    };
    for(const card of document.querySelectorAll('[data-card]')){
     if(!visible(card))continue;
     const foot=card.querySelector('[data-slot=window-chrome-footer]');
     const art=card.querySelector('[data-frieze]');
     if(!foot)continue;
     if(card.dataset.card==="hero" && card.getBoundingClientRect().height<279)problems.push(["hero",card.getBoundingClientRect().height]);
     for(const label of foot.querySelectorAll('[data-slot=window-chrome-footer-left] > span')){
      const r=label.getBoundingClientRect(),c=label.parentElement.getBoundingClientRect();
      if(Math.abs(r.y+r.height/2-c.y-c.height/2)>1.5)problems.push(["center",label.textContent]);
     }
     for(const el of foot.children)if(visible(el))fit(el,card,"footer");
     if(art && art.getBoundingClientRect().bottom>foot.getBoundingClientRect().top+2)problems.push(["overlap",card.dataset.card]);
    }
    for(const el of document.querySelectorAll('button,a,select,input,h1,h2,h3')){
      if(!visible(el)||el.closest('[data-placed],svg,[data-stage]'))continue;
      const r=el.getBoundingClientRect();
      if(r.top>=innerHeight||r.bottom<=0)continue;
      if(r.left< -2||r.right>innerWidth+2)problems.push(["outside",el.textContent.slice(0,25),Math.round(r.left),Math.round(r.right)]);
      const cropped=el.closest('[data-card^="asset:"]') && getComputedStyle(el).textOverflow==="ellipsis" && el.querySelector('span[title]')?.title===el.textContent;
      if(!cropped && el.matches('button,a,h1,h2,h3') && el.scrollWidth>el.clientWidth+3 && el.clientWidth>10)problems.push(["text",el.textContent.slice(0,25),el.scrollWidth,el.clientWidth]);
    }
    return [document.documentElement.scrollWidth,problems.slice(0,12),document.querySelector("h1")?.textContent?.slice(0,40)];
   });
   console.log(name,width,JSON.stringify(report));
   if(report[0]>width+1||report[1].length)issues.push([name,width,report]);
   if(width<900||report[1].length)await page.screenshot({path:join(out,name+width+".png")});
  }
 }
 console.log("issues",issues.length);
 assert.deepEqual(issues,[]);
}finally{await browser.close()}
