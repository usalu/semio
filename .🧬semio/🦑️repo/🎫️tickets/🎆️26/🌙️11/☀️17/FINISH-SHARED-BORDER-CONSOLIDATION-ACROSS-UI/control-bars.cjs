const path=require("node:path"), fs=require("node:fs"), assert=require("node:assert/strict");
const read=file=>fs.readFileSync(file,"utf8");
const fixture=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/bars.json"));
const ui="🧰️framework/🔨️modules/🖱️ui";
const theme=ui+"/🧵️styles/🎨️.css";
async function run(){
 const compiler=await require("@tailwindcss/node").compile(read(theme),{base:path.dirname(path.resolve(theme)),onDependency(){}});
 const bundle=await require("esbuild").build({
  stdin:{resolveDir:process.cwd(),loader:"tsx",contents:`
    import React from "react";
    import {createRoot} from "react-dom/client";
    import {TutorialBar} from "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🎥️tutorial-ui/🟦️.tsx";
    import {DesktopTitlebar} from "./🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🖥️fullscreen/🟦️.tsx";
    window.calls=[];
    const run=id=>()=>window.calls.push(id);
    const controls=Object.fromEntries(window.layout.window.map(id=>[id,run(id)]));
    createRoot(document.querySelector("main")).render(<><DesktopTitlebar title="Anwendungsfenster und Werkzeuge" controls={controls} />
    <TutorialBar title="Kapitel" durationMs={10000} playing={false} rate={1} muted={false} captionsOn recording recordAvailable
      clock={{subscribe:()=>()=>{},getTimeMs:()=>0}} chapters={[]}
      onPlayPause={run("play")} onStop={run("stop")} onRateChange={run("rate")} onMutedChange={run("mute")} onCaptionsChange={run("captions")}
      onRecordToggle={run("record")} onAddChapter={run("addChapter")} onSeek={run("seek")}/></>);
  `},bundle:true,jsx:"automatic",write:false,define:{"process.env.NODE_ENV":'"production"'},logLevel:"silent",
 });
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
 try {
  const page=await browser.newPage({viewport:{width:1100,height:480}});
  await page.setContent('<!doctype html><html lang="de"><body class="semio-scope"><main style="width:640px;height:320px;display:flex;flex-direction:column;justify-content:flex-end;--chip-row-height:24px"></main></body></html>');
  await page.evaluate(data=>window.layout=data,fixture);
  await page.addScriptTag({content:bundle.outputFiles[0].text});
  page.on("pageerror",e=>console.log(e.message.slice(0,320)));await page.waitForSelector('[data-slot="tutorial-time"]',{timeout:3000});
  const classes=await page.evaluate(()=>[...document.querySelectorAll("[class]")].flatMap(e=>[...e.classList]));
  await page.addStyleTag({content:compiler.build([...new Set(classes)])});
  for(const width of [176,320,960]) {
    await page.locator("main").evaluate((el,w)=>el.style.width=w+"px",width);
    const buttons=page.locator('[data-slot="desktop-window-controls"] button');
    for(const button of await buttons.all())await button.click({timeout:2000});
    for(const id of fixture.tutorial){
      const target=page.locator('[id="ui.tutorial.'+id+'"]');
      await target.focus();
      await page.waitForFunction(()=>{const el=document.activeElement,r=el.getBoundingClientRect(),p=el.closest("nav")?.getBoundingClientRect();return p&&r.left>=p.left-1&&r.right<=p.right+1&&r.width>0},null,{timeout:1600});
      await page.keyboard.press("Enter");
    }
    const result=await page.evaluate(()=>{
      const stats=[...document.querySelectorAll('[data-slot="desktop-window-controls"],[data-slot="tutorial-controls"]')].map(row=>{
       const rects=[...row.children].filter(c=>getComputedStyle(c).position!=='absolute'&&getComputedStyle(c).position!=='fixed').map(c=>c.getBoundingClientRect()).filter(r=>r.width);
       return [row.clientHeight,row.clientWidth,row.scrollWidth,Math.max(...rects.slice(1).map((r,i)=>Math.abs(r.left-rects[i].right)))];
      });
      return {stats,calls:window.calls.splice(0)};
    });
    console.log(width,result);
    assert.deepEqual(result.calls,[...fixture.window,...fixture.tutorial]);
    assert.equal(result.stats.length,2);
    for(const [h,w,scroll,gap]of result.stats){assert(h>0&&w<=width&&gap<=0.5)}
  }
 }finally{await browser.close()}
}
run().catch(e=>{console.error(e.message.slice(0,1200));process.exitCode=1});
