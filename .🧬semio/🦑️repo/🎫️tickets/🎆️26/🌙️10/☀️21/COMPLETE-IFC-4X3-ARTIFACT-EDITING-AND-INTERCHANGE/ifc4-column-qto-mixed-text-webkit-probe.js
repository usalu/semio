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
    throw Error(label+" | "+get("status")?.textContent+" | "+get("ifc-column-depth-status")?.textContent);
  };
  const enabled=id=>wait(()=>get(id)?.matches(":enabled")&&get(id),id);
  const select=(element,value,event="change")=>{
    element.value=value;element.dispatchEvent(new Event(event,{bubbles:true}));
  };
  const sha=async bytes=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");
  try{
    mark("start");
    const [image,keys]=await Promise.all([fetch("/proof-quantity.ifc"),fetch("/proof-case.json")]);
    if(!image.ok||!keys.ok)throw Error("fixture unavailable");
    const source=await image.arrayBuffer(),expected=await keys.json();
    mark("language");
    select(await enabled("language"),"en");
    mark("sample");
    const file=await wait(()=>get("file")?.onchange&&get("file"),"file");
    const transfer=new DataTransfer();
    transfer.items.add(new File([source],"mixed-column.ifc",{type:"application/x-ifc"}));
    file.files=transfer.files;
    file.dispatchEvent(new Event("change",{bubbles:true}));
    mark("selection");
    select(await enabled("entity-search"),"512","input");
    await wait(()=>get("entity")?.querySelector('option[value="512"]'),"entity #512");
    select(await enabled("entity"),"512");

    let captured,suppress=true;
    const create=URL.createObjectURL.bind(URL),anchorClick=HTMLAnchorElement.prototype.click;
    URL.createObjectURL=blob=>{captured=blob;return create(blob);};
    HTMLAnchorElement.prototype.click=function(){if(!suppress||!this.download||!this.href.startsWith("blob:"))anchorClick.call(this);};
    const history=[];
    const exportExact=async native=>{
      captured=undefined;suppress=!native;
      (await enabled("export")).click();
      const blob=await wait(()=>captured instanceof Blob&&captured,"native export");
      const actual=await sha(await blob.arrayBuffer());
      const want=expected[history.length];
      if(actual!==want)throw Error("unexpected IFC export at event "+history.length+" ("+actual+" != "+want+")");
      history.push(actual);
      return blob;
    };
    const field=async(key,value)=>{
      select(await enabled("field"),key);
      select(await enabled("name"),value,"input");
      (await enabled("apply")).click();
    };
    mark("raster");
    await enabled("download-preview");
    const frame=get("view").toDataURL();
    mark("edit");
    await field("name","Named");
    await exportExact(false);
    (await enabled("ifc-column-depth-inspect")).click();
    await wait(()=>get("ifc-column-depth-inspection").textContent==="Extrusion depth: 3. m","native depth");
    select(await enabled("ifc-column-depth"),"4.","input");
    (await enabled("ifc-column-depth-apply")).click();
    await exportExact(false);
    await enabled("download-preview");
    if(get("view").toDataURL()===frame)throw Error("depth did not change model raster");
    await field("description","Described");
    await exportExact(false);
    for(let i=0;i<3;i++){(await enabled("undo")).click();await exportExact(false);}
    for(let i=0;i<3;i++){(await enabled("redo")).click();await exportExact(false);}
    mark("export");
    const blob=await exportExact(true);
    URL.createObjectURL=create;
    HTMLAnchorElement.prototype.click=anchorClick;
    report({ok:true,engine:navigator.userAgent,history,rasterChanged:true,ifc:await blob.text()});
  }catch(error){report({ok:false,engine:navigator.userAgent,error:phase+": "+String(error)});}
})();
true;
