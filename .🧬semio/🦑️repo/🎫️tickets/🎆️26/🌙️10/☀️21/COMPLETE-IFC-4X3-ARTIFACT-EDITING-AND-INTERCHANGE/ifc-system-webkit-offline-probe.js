/** 🌐 Checks the verified offline shell using the actual macOS WebKit host. */
(async()=>{
  if(window.ifcOfflineProbeRunning)return;
  window.ifcOfflineProbeRunning=true;
  const report=value=>window.webkit.messageHandlers.proof.postMessage(value);
  let phase="start";
  const mark=value=>{phase=value;};
  const wait=async(callback,limit=120)=>{
    for(let i=0;i<limit;i++){
      const result=await callback();
      if(result)return result;
      await new Promise(resolve=>setTimeout(resolve,50));
    }
    throw Error("timeout at "+phase);
  };
  const enabled=id=>wait(()=>{phase=id;const node=document.getElementById(id);return node&&!node.disabled&&node;});
  const change=(node,value)=>{node.value=value;node.dispatchEvent(new Event("change",{bubbles:true}));};
  const digest=async data=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",data)),byte=>byte.toString(16).padStart(2,"0")).join("");
  const key="ifc-test-webkit-offline";
  const captured=[];
  const create=URL.createObjectURL.bind(URL);
  URL.createObjectURL=blob=>{captured.push(blob);return create(blob);};
  const click=HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click=function(){if(!this.href.startsWith("blob:"))click.call(this);};
  const exported=async()=>{
    const before=captured.length;
    (await enabled("export")).click();
    const file=await wait(()=>captured.slice(before).find(blob=>blob.type!=="image/png"));
    return digest(await file.arrayBuffer());
  };
  try{
    if(!isSecureContext||!navigator.serviceWorker||!window.caches)throw Error("offline worker storage is unavailable in this WebKit host");
    if(!sessionStorage.getItem(key)){
      mark("start");
      const language=await enabled("language");
      if(!language.value)change(language,"en");
      mark("language");
      await wait(()=>!!navigator.serviceWorker.controller);
      const shouldEvict=new URL(location.href).searchParams.has("evict-index");
      let entryHash;
      if(shouldEvict){
        const index=new URL("index.html",location.href);
        if(sessionStorage.getItem("ifc-test-webkit-evicted")!=="yes"){
          const cache=await caches.open((await caches.keys())[0]);
          if(!await cache.delete(index))throw Error("the initial cache entry was absent");
          sessionStorage.setItem("ifc-test-webkit-evicted","yes");
          if(!(await fetch("/proof-evict",{method:"POST"})).ok)throw Error("the origin did not enable the delayed reload");
          location.reload();
          return;
        }
        mark("repair");
        entryHash=await wait(async()=>{
          const response=await caches.match(index);
          if(response)return digest(await response.arrayBuffer());
        });
      }
      mark("sample");
      const sample=await wait(()=>{
        const control=document.getElementById("sample");
        return !document.getElementById("editor")?.hidden&&typeof control?.onclick==="function"&&!control.disabled&&control;
      });
      sample.click();
      const entity=await enabled("entity");
      await wait(()=>Array.from(entity.options).some(option=>option.value==="16"));
      change(entity,"16");
      const original=await exported();
      mark("edit");
      const name=await enabled("name");
      name.value="Verified WebKit offline draft";
      name.dispatchEvent(new Event("input",{bubbles:true}));
      (await enabled("apply")).click();
      await enabled("undo");
      const edited=await exported();
      if(edited===original)throw Error("native edit was not observed");
      (await enabled("draft-save")).click();
      await wait(()=>document.getElementById("draft-status")?.textContent==="Local draft saved");
      sessionStorage.setItem(key,JSON.stringify({original,edited,entryHash,local:localStorage.getItem("ifc.editor.language"),tab:sessionStorage.getItem("ifc.editor.language")}));
      if(!(await fetch("/proof-offline",{method:"POST"})).ok)throw Error("origin cut refused");
      location.reload();
      return;
    }
    mark("selection");
    await wait(()=>!!navigator.serviceWorker.controller);
    const detectedLanguage=document.getElementById("language")?.value||null;
    if(!detectedLanguage&&new URL(location.href).searchParams.has("allow-language-reselection"))change(await enabled("language"),"en");
    await wait(()=>!document.getElementById("editor")?.hidden&&typeof document.getElementById("sample")?.onclick==="function");
    (await enabled("draft-resume")).click();
    const documents=await enabled("draft-documents");
    const documentId=await wait(()=>Array.from(documents.options).find(row=>row.value)?.value);
    change(documents,documentId);
    const revisions=await enabled("draft-revisions");
    const revision=await wait(()=>Array.from(revisions.options).find(row=>row.value)?.value);
    change(revisions,revision);
    (await enabled("draft-open")).click();
    await wait(()=>document.getElementById("draft-status")?.textContent.startsWith("Local draft restored"));
    const {original,edited,entryHash}=JSON.parse(sessionStorage.getItem(key));
    mark("export");
    const restored=await exported();
    (await enabled("undo")).click();
    await enabled("redo");
    const undone=await exported();
    if(restored!==edited||undone!==original)throw Error("restored native bytes differ");
    report({ok:true,engine:navigator.userAgent,original,edited,restored,undone,detectedLanguage,entryHash});
  }catch(error){report({ok:false,engine:navigator.userAgent,error:phase+": "+String(error)+" | "+JSON.stringify({title:document.title,controller:!!navigator.serviceWorker?.controller,loader:document.getElementById("loader-status")?.textContent,draft:document.getElementById("draft-status")?.textContent,language:document.getElementById("language")?.value,stored:localStorage.getItem("ifc.editor.language"),tab:sessionStorage.getItem("ifc.editor.language"),beforeReload:JSON.parse(sessionStorage.getItem(key)??"null"),editorHidden:document.getElementById("editor")?.hidden,workerVersion:document.documentElement.dataset.ifcWorkerVersion,docs:document.getElementById("draft-documents")?.options.length,revisions:document.getElementById("draft-revisions")?.options.length,body:document.body?.textContent?.slice(0,100)})});}
})();
true;
