(async () => {
  const report=value=>window.webkit.messageHandlers.proof.postMessage(value);
  let phase="startup";
  const wait=async predicate=>{
    for(let i=0;i<200;i++){
      const value=predicate();
      if(value)return value;
      await new Promise(resolve=>setTimeout(resolve,100));
    }
    throw Error("timeout at "+phase);
  };
  const change=(node,value)=>{
    node.value=value;
    node.dispatchEvent(new Event("change",{bubbles:true}));
  };
  try {
    const created=[];
    const create=URL.createObjectURL.bind(URL);
    URL.createObjectURL=blob=>{ created.push(blob);return create(blob); };
    const language=await wait(()=>document.readyState==="complete"&&document.querySelector("#language"));
    change(language,"de");
    phase="sample";
    const sample=await wait(()=>{
      const button=document.querySelector("#sample");
      return button&&!button.disabled&&typeof button.onclick==="function"&&button;
    });
    sample.click();
    phase="view";
    const direction=await wait(()=>{
      const selector=document.querySelector("#view-direction");
      return selector&&!selector.disabled&&selector;
    });
    change(direction,"top");
    const button=await wait(()=>{
      const control=document.querySelector("#download-preview");
      return control&&!control.disabled&&control;
    });
    if(button.textContent!=="Ansicht als PNG herunterladen")throw Error("German download label unavailable");
    const canvas=document.querySelector("#view");
    const pixels=canvas.getContext("2d").getImageData(0,0,canvas.width,canvas.height);
    const digest=await crypto.subtle.digest("SHA-256",pixels.data);
    const rgba=[...new Uint8Array(digest)].map(byte=>byte.toString(16).padStart(2,"0")).join("");
    phase="download";
    button.click();
    const blob=await wait(()=>created.find(item=>item.type==="image/png"));
    const data=await new Promise((resolve,reject)=>{
      const reader=new FileReader();
      reader.onload=()=>resolve(reader.result);
      reader.onerror=()=>reject(reader.error);
      reader.readAsDataURL(blob);
    });
    report({ok:true,engine:navigator.userAgent,png:data.split(",")[1],rgba,width:pixels.width,height:pixels.height});
  } catch(error) {
    report({ok:false,engine:navigator.userAgent,error:phase+": "+String(error)});
  }
})();
true;
