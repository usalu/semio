/** ⏲️ Samples native WebKit scheduling and the editor canvas in a detached test host. */
(async()=>{
  const receive=value=>window.webkit.messageHandlers.proof.postMessage(value);
  let phase="start",raf=0,ticks=0,frameId=0,timerId=0;
  const frame=()=>{raf++;frameId=requestAnimationFrame(frame);};
  const mark=label=>{phase=label;receive({phase:label});};
  const sleep=milliseconds=>new Promise(resolve=>setTimeout(resolve,milliseconds));
  const wait=async predicate=>{
    for(let i=0;i<80;i++){
      const result=predicate();
      if(result)return result;
      await sleep(100);
    }
    throw new Error("Wait expired in "+phase);
  };
  const change=(input,value)=>{
    input.value=value;
    input.dispatchEvent(new Event("change",{bubbles:true}));
  };
  try {
    mark("start");
    frameId=requestAnimationFrame(frame);
    timerId=setInterval(()=>ticks++,150);
    mark("language");
    const language=await wait(()=>document.readyState==="complete"&&document.querySelector("#language"));
    change(language,"en");
    mark("sample");
    const sample=await wait(()=>{
      const button=document.querySelector("#sample");
      return button&&!button.disabled&&typeof button.onclick==="function"&&button;
    });
    sample.click();
    mark("selection");
    const entity=await wait(()=>{
      const select=document.querySelector("#entity");
      return select&&[...select.options].some(option=>option.value==="16")&&select;
    });
    change(entity,"16");
    mark("raster");
    const start=performance.now(),startRaf=raf,startTicks=ticks;
    await sleep(1800);
    const canvas=document.querySelector("#view"),box=canvas.getBoundingClientRect();
    const context=canvas.getContext("2d");
    let opaque=0;
    if(canvas.width>0&&canvas.height>0){
      const pixels=context.getImageData(0,0,canvas.width,canvas.height).data;
      for(let i=3;i<pixels.length;i+=4) if(pixels[i]>=128) opaque++;
    }
    receive({ok:true,engine:navigator.userAgent,probe:"detached-scheduling",visibility:document.visibilityState,elapsed:performance.now()-start,timers:ticks-startTicks,frames:raf-startRaf,canvas:[canvas.width,canvas.height],css:[box.width,box.height],opaque});
  } catch(error) {
    receive({ok:false,engine:navigator.userAgent,probe:"detached-scheduling",visibility:document.visibilityState,phase,raf,ticks,error:String(error)});
  } finally {
    cancelAnimationFrame(frameId);
    clearInterval(timerId);
  }
})();
true;
