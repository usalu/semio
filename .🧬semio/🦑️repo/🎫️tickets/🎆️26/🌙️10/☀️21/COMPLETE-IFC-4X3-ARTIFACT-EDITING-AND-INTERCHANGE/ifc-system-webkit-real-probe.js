(async () => {
  const report = value => window.webkit.messageHandlers.proof.postMessage(value);
  let phase = "start";
  const mark = value => { phase = value; report({phase}); };
  const wait = async predicate => {
    for(let n=0;n<400;n++){
      const value=predicate();
      if(value)return value;
      await new Promise(resolve=>setTimeout(resolve,100));
    }
    throw Error("timeout at "+phase);
  };
  const input=(element,value,event)=>{
    element.value=value;
    element.dispatchEvent(new Event(event,{bubbles:true}));
  };
  const find=id=>document.getElementById(id);
  const enabled=id=>{const el=find(id);return el&&!el.disabled&&!el.hidden&&el;};
  try{
    mark("start");
    const bytes=await (await fetch("/proof-real.ifc")).blob();
    mark("language");
    const language=await wait(()=>enabled("language")&&document.readyState==="complete"&&find("language"));
    input(language,"en","change");
    mark("sample");
    const file=await wait(()=>enabled("file")&&typeof find("file").onchange==="function"&&find("file"));
    const transfer=new DataTransfer();
    transfer.items.add(new File([bytes],"nakagin-native.ifc",{type:"application/x-ifc"}));
    file.files=transfer.files;
    file.dispatchEvent(new Event("change",{bubbles:true}));
    mark("selection");
    const entity=await wait(()=>enabled("entity")&&Array.from(find("entity").options).some(option=>option.value==="16976")&&find("entity"));
    input(entity,"16976","change");
    (await wait(()=>enabled("inspect-properties"))).click();
    const row=await wait(()=>find("property-selector")&&Array.from(find("property-selector").options).find(option=>option.textContent.includes("rotation")));
    input(find("property-selector"),row.value,"change");
    mark("edit");
    (await wait(()=>enabled("earlier-property-check"))).click();
    await wait(()=>enabled("property-apply"));
    const real=find("property-number");
    if(real.readOnly||real.value!=="90")throw Error("unexpected real edit state");
    input(real,"9.10E1","input");
    find("property-apply").click();
    await wait(()=>enabled("undo")&&enabled("export"));
    mark("export");
    const created=[], create=URL.createObjectURL.bind(URL);
    URL.createObjectURL=blob=>{created.push(blob);return create(blob);};
    find("export").click();
    const blob=await wait(()=>created.at(-1)),ifc=await blob.text();
    report({ok:true,engine:navigator.userAgent,entity:entity.value,ifc});
  }catch(error){
    report({ok:false,error:phase+": "+String(error),engine:navigator.userAgent});
  }
})();
true;
