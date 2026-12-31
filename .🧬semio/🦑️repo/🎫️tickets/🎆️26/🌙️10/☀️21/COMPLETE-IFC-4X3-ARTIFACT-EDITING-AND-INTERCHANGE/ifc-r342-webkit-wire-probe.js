/** 🖼️ Checks native system WebKit rendering and exact export of source-proven IFC wire. */
(async()=>{
  const send=value=>window.webkit.messageHandlers.proof.postMessage(value);
  let phase="start";
  const mark=value=>{phase=value;send({phase});};
  const get=id=>document.getElementById(id);
  async function wait(predicate){
    const limit=performance.now()+8000;
    while(performance.now()<limit){
      const value=predicate();
      if(value)return value;
      await new Promise(resolve=>setTimeout(resolve,25));
    }
    throw Error("timed out");
  }
  const visible=id=>wait(()=>get(id)?.matches(":enabled")&&!get(id).hidden&&get(id));
  const select=(input,value,event="change")=>{
    input.value=value;
    input.dispatchEvent(new Event(event,{bubbles:true}));
  };
  async function pick(id){
    select(await visible("entity-search"),id,"input");
    await wait(()=>[...get("entity").options].some(option=>option.value===id));
    select(await visible("entity"),id);
  }
  const cyan=()=>{
    const canvas=get("view");
    if(!canvas?.width||!canvas.height)return 0;
    const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height).data;
    let count=0;
    for(let i=0;i<pixels.length;i+=4)
      if(pixels[i]===0&&pixels[i+1]===216&&pixels[i+2]===232&&pixels[i+3]===255)count++;
    return count;
  };
  try{
    const response=await fetch("/proof-quantity.ifc");
    if(!response.ok)throw Error("fixture unavailable");
    const bytes=await response.arrayBuffer();
    mark("sample");
    select(await visible("language"),"de");
    const file=await wait(()=>typeof get("file")?.onchange==="function"&&get("file"));
    const transfer=new DataTransfer();
    transfer.items.add(new File([bytes],"cube-advanced-brep.ifc",{type:"application/x-ifc"}));
    file.files=transfer.files;
    file.dispatchEvent(new Event("change",{bubbles:true}));
    mark("selection");
    await pick("181");
    const show=await visible("lower-wire-show");
    show.click();
    (await visible("lower-wire-stop")).click();
    await wait(()=>get("lower-wire-status")?.textContent?.includes("abgebrochen"));
    const before=cyan();
    mark("raster");
    show.click();
    const status=await wait(()=>{
      const text=get("lower-wire-status")?.textContent;
      return text?.includes("#49, #61, #57, #53")&&text;
    });
    if(!status.includes("Trimmung und Körper nicht geprüft")||!status.includes("nicht zum Messen"))
      throw Error("missing scope explanation");
    const painted=await wait(()=>cyan()>before+20&&cyan());
    const focus=await visible("focus-selection");
    focus.click();
    mark("edit");
    await pick("21");
    await wait(()=>get("lower-wire-show")?.hidden&&cyan()<painted);
    mark("export");
    let captured;
    const create=URL.createObjectURL.bind(URL);
    URL.createObjectURL=blob=>{captured=blob;return create(blob);};
    (await visible("export")).click();
    const blob=await wait(()=>captured instanceof Blob&&captured);
    URL.createObjectURL=create;
    send({ok:true,engine:navigator.userAgent,status,painted,previousCyan:before,exactPreviewOnly:true,ifc:await blob.text()});
  }catch(error){
    send({ok:false,engine:navigator.userAgent,error:phase+": "+String(error)});
  }
})();
true;
