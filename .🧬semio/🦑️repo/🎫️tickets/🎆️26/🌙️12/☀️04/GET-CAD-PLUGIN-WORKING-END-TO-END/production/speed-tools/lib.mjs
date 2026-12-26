import { chromium } from "/Users/ueli/Documents/semio/node_modules/playwright/index.mjs";
export const sleep=ms=>new Promise(d=>setTimeout(d,ms));
export const open=async(profile,url,init)=>{
  const context=await chromium.launchPersistentContext(profile,{channel:"chrome",headless:true,viewport:{width:1400,height:900},args:["--use-angle=metal","--enable-gpu","--ignore-gpu-blocklist",...(process.env.MAP?[`--host-resolver-rules=MAP ${process.env.MAP_ORIGIN??"127.0.0.1:8788"} ${process.env.MAP}`]:[])]});
  const page=context.pages()[0]??await context.newPage();
  if(init) await page.addInitScript(init);
  page.on("pageerror",e=>console.log("pageerror",e.message));
  const start=Date.now();
  await page.goto(url);
  await page.waitForSelector("#cad-play-shape .semio-world-3d-host[data-instances-json]",{timeout:200000});
  const count=()=>page.evaluate(()=>{const h=document.querySelector("#cad-play-shape .semio-world-3d-host");return h?JSON.parse(h.dataset.instancesJson??"[]").length:-1;});
  const until=async(ok,ms=20000)=>{const s=Date.now();for(;;){const n=await count();if(ok(n))return n;if(Date.now()-s>ms)return -1;await sleep(20);}};
  return {context,page,count,until,start};
};
