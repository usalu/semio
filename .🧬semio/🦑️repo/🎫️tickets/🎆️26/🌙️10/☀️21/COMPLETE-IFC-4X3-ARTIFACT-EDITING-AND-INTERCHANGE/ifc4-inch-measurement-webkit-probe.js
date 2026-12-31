(async () => {
  const report=value=>window.webkit.messageHandlers.proof.postMessage(value);
  let phase="start";
  const mark=value=>{phase=value;report({phase});};
  const get=id=>document.getElementById(id);
  const wait=async(predicate,label)=>{
    const deadline=performance.now()+8000;
    while(performance.now()<deadline){
      const value=await predicate();
      if(value)return value;
      await new Promise(resolve=>setTimeout(resolve,25));
    }
    throw Error(label+" | "+get("status")?.textContent+" | "+get("measure-status")?.textContent);
  };
  const enabled=id=>wait(()=>get(id)?.matches(":enabled")&&get(id),id);
  const select=(element,value,event="change")=>{
    element.value=value;element.dispatchEvent(new Event(event,{bubbles:true}));
  };
  const measure=()=>get("measure-status").textContent;
  try{
    mark("start");
    const response=await fetch("/proof-quantity.ifc");
    if(!response.ok)throw Error("fixture unavailable");
    const source=await response.arrayBuffer();
    mark("language");
    select(await enabled("language"),"en");
    mark("sample");
    const file=await wait(()=>get("file")?.onchange&&get("file"),"file");
    const transfer=new DataTransfer();
    transfer.items.add(new File([source],"column-straight-rectangle-tessellation.ifc",{type:"application/x-ifc"}));
    file.files=transfer.files;
    file.dispatchEvent(new Event("change",{bubbles:true}));
    mark("selection");
    select(await enabled("entity-search"),"71","input");
    await wait(()=>get("entity")?.querySelector('option[value="71"]'),"entity #71");
    select(await enabled("entity"),"71");
    (await enabled("isolate")).click();
    await wait(()=>get("status").textContent.includes("Isolated"),"isolate");
    select(await enabled("view-direction"),"front");
    (await enabled("fit")).click();
    await enabled("download-preview");
    mark("raster");
    (await enabled("measure")).click();
    if(get("measure-snap").disabled)(await enabled("surface-edges")).click();
    const snap=await enabled("measure-snap");
    if(snap.getAttribute("aria-pressed")!=="true")snap.click();
    await wait(()=>snap.getAttribute("aria-pressed")==="true","snap active");
    const canvas=get("view");
    canvas.scrollIntoView({block:"center"});
    await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
    const {width,height}=canvas,data=canvas.getContext("2d").getImageData(0,0,width,height).data;
    let left=width,right=0,top=height,bottom=0;
    for(let y=0;y<height;y++)for(let x=0;x<width;x++){
      if(data[4*(y*width+x)+3]<128)continue;
      left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
    }
    if(bottom-top<100||right-left<8)throw Error("empty or small raster "+[left,right,top,bottom]);
    const box=canvas.getBoundingClientRect();
    const offsetX=box.left+canvas.clientLeft,offsetY=box.top+canvas.clientTop;
    const x=offsetX+left*canvas.clientWidth/width+2;
    const from=offsetY+top*canvas.clientHeight/height+2,to=offsetY+bottom*canvas.clientHeight/height-2;
    const capture=canvas.setPointerCapture;
    canvas.setPointerCapture=()=>{};
    const click=clientY=>{
      const event={pointerId:1,pointerType:"mouse",button:0,clientX:x,clientY,bubbles:true};
      canvas.dispatchEvent(new PointerEvent("pointerdown",{...event,buttons:1}));
      canvas.dispatchEvent(new PointerEvent("pointerup",event));
    };
    click(from);
    await wait(()=>/second/i.test(measure()),"second snap point");
    click(to);
    canvas.setPointerCapture=capture;
    mark("edit");
    const english=await wait(()=>measure().includes("3.048 m")&&measure(),"exact English measurement");
    select(await enabled("language"),"de");
    const german=await wait(()=>measure().includes("3,048 m")&&measure(),"exact German measurement");
    (await enabled("measure-clear")).click();
    await wait(()=>/ersten/i.test(measure()),"clear");
    (await enabled("measure")).click();
    await wait(()=>get("measure").getAttribute("aria-pressed")==="false","close");
    mark("export");
    let captured;
    const create=URL.createObjectURL.bind(URL);
    URL.createObjectURL=blob=>{captured=blob;return create(blob);};
    (await enabled("export")).click();
    const blob=await wait(()=>captured instanceof Blob&&captured,"native export");
    URL.createObjectURL=create;
    report({ok:true,engine:navigator.userAgent,english,german,ifc:await blob.text()});
  }catch(error){report({ok:false,engine:navigator.userAgent,error:phase+": "+String(error)});}
})();
true;
