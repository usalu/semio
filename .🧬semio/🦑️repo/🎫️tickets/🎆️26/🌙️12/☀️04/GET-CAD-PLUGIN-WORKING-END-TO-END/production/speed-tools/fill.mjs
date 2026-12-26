import { open, sleep } from "./lib.mjs";
import { execSync } from "node:child_process";
const url="http://127.0.0.1:8788/", stops=[20,150,500];
let s=await open("./profile",url); await sleep(5000);
let n=await s.count(), i=0, lost=0;
console.log("start",n);
const cdp=async()=>s.context.newCDPSession(s.page);
for(const stop of stops){
  while(n<stop){
    i++; const x=60+(i%9)*14,y=320+(Math.floor(i/9)%6)*8;
    await s.page.keyboard.press("Shift+B"); await sleep(40);
    for(const [a,b] of [[x,y],[x+80,y+30],[x+80,y-40]]){await s.page.mouse.move(a,b);await sleep(20);await s.page.mouse.down();await sleep(20);await s.page.mouse.up();await sleep(20);}
    const got=await s.until(c=>c>n,15000);
    if(got<0){lost++; for(let k=0;k<3;k++)await s.page.keyboard.press("Escape"); await sleep(800); n=await s.count(); if(lost>15)throw new Error("lost");continue;}
    n=got; if(n%50===0)console.log("at",n,"lost",lost,new Date().toTimeString().slice(0,8));
  }
  await sleep(6000); await s.context.close();
  execSync(`rm -rf profile-${stop}; cp -cR profile profile-${stop}`);
  console.log("saved",stop,n,"lost",lost);
  if(stop!==500){s=await open("./profile",url); await s.until(c=>c>=n,240000); await sleep(4000); n=await s.count();}
}
