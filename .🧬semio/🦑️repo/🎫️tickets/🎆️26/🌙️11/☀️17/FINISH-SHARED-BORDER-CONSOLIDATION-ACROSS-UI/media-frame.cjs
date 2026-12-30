const assert=require("node:assert/strict");
const cases=require("./media-frame.json");
const entry="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎬️media/🌐️browser/🎛️host/🟦️.ts";
(async()=>{
 const bundle=await require("esbuild").build({entryPoints:[entry],plugins:[{name:"empty-video",setup(build){
  build.onLoad({filter:/lifecycle.*ts$/},async({path})=>{
    if(!path.includes("🎬️media"))return;
    const source=require("node:fs").readFileSync(path,"utf8");
    return {loader:"ts",contents:source.replace("return collectExport({ ...operation, outputPort: MEDIA_PLAYBACK_OUTPUT_PORT }", 'if(operation.mediaType==="video/mp4")return Promise.resolve({mediaType:"video/mp4",chunks:[]});return collectExport({ ...operation, outputPort: MEDIA_PLAYBACK_OUTPUT_PORT }')};
  });
 }}],bundle:true,define:{"import.meta.vitest":"false"},logLevel:"error",format:"iife",globalName:"media",write:false,platform:"browser"});
 const browser=await require("playwright").chromium.launch({channel:"chromium",headless:true});
 try {
  const page=await browser.newPage();
  await page.addScriptTag({content:bundle.outputFiles[0].text});
  for(const row of cases){
   const metrics=await page.evaluate(async data=>{
    const overlay=media.createBrowserMediaOverlay(document.body,()=>new Proxy({},{get:()=>()=>new Promise(()=>{})}));
    const rect={x:0,y:0,width:data.width,height:data.height};
    const slot={token:"sample",windowId:"left",nodeId:"1",nodeKey:"player",paintOrder:0,rect,clip:rect,occluded:false,props:{kind:"audio",mediaType:"audio/wav",locale:data.locale,selectionStartMs:null,selectionEndMs:null,capability:{status:"ready"},resource:{revision:1,generation:1},labels:data}};
    overlay.accept([slot]);
    const host=document.querySelector("[data-media-slot]");
    const button=host.querySelector("button");
    button.focus();
    button.scrollIntoView({block:"nearest"});
    const css=getComputedStyle(host);
    const visible=button.getBoundingClientRect().bottom<=data.height+1;
    const metrics=[css.gap,css.padding,host.scrollWidth<=host.clientWidth,visible,host.hasAttribute("data-shared-border-frame"),button.hasAttribute("data-shared-border-cell")];
    overlay.accept([{...slot,occluded:true}]);
    metrics.push(host.inert);
    overlay.accept([slot]);
    button.click();
    metrics.push(host.textContent===data.cancelled);
    overlay.accept([{...slot,props:{...slot.props,kind:"video",mediaType:"video/mp4",positionMs:0,durationMs:12000,labels:new Proxy(data,{get:(o,k)=>o[k]??k})}}]);
    await Promise.resolve();
    await Promise.resolve();
    const player=document.querySelector("video");
    metrics.push(!!player && player.clientHeight>=data.height/2);
    const end=document.querySelectorAll("input")[2];
    end.focus();
    end.scrollIntoView({block:"nearest"});
    metrics.push(end.getBoundingClientRect().bottom<=data.height+1 && end.parentElement.parentElement.parentElement.scrollWidth<=data.width);
    overlay.dispose();
    metrics.push(!host.isConnected);
    return metrics;
   },row);
   assert.deepEqual(metrics,["0px","0px",true,true,true,true,true,true,true,true,true]);
   console.log(row.locale,metrics);
  }
 } finally {await browser.close()}
})().catch(error=>{console.error(error);process.exitCode=1});
