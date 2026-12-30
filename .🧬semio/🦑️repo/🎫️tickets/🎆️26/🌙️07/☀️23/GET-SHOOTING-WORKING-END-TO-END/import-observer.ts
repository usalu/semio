/** Installs passive browser-event diagnostics before application code loads. */
export function observeBrowserImportsV1():void {
 const records:{kind:string;detail:unknown}[]=[];
 const documentRef=document;
 (window as unknown as {__semioImportDiagnostics:typeof records}).__semioImportDiagnostics=records;
 const record=(kind:string,detail:unknown)=>{if(records.length<200){const event={kind,detail};records.push(event);console.debug("[semio-import-diagnostic]",JSON.stringify(event))}};
 const originalCreate=document.createElement;
 document.createElement=new Proxy(originalCreate,{apply(target,self,args){
  const element=Reflect.apply(target,self,args) as HTMLElement;
  if(element instanceof HTMLInputElement){
   element.addEventListener("change",()=>{if(element.type==="file")record("picker-change",Array.from(element.files??[],file=>({name:file.name,size:file.size}))) });
   element.addEventListener("cancel",()=>{if(element.type==="file")record("picker-cancel",null)});
  }
  return element;
 }}) as typeof document.createElement;
 const readBlob=Blob.prototype.arrayBuffer;
 if(typeof readBlob==="function")Blob.prototype.arrayBuffer=new Proxy(readBlob,{
  apply(target,blob,args){
   const pending=Reflect.apply(target,blob,args) as Promise<ArrayBuffer>;
   if(blob instanceof File){
    record("file-array-buffer-start",{name:blob.name,bytes:blob.size});
    void pending.then(
     bytes=>{record("file-array-buffer-load",{name:blob.name,bytes:bytes.byteLength});void crypto.subtle.digest("SHA-256",bytes).then(hash=>record("file-array-buffer-sha256",{name:blob.name,bytes:bytes.byteLength,sha256:Array.from(new Uint8Array(hash),byte=>byte.toString(16).padStart(2,"0")).join("")}))},
     (error:unknown)=>record("file-array-buffer-error",{name:blob.name,error:error instanceof Error?error.name:"unknown"}),
    );
   }
   return pending;
  },
 });
 window.FileReader=new Proxy(window.FileReader,{construct(target,args,newTarget){
  const reader=Reflect.construct(target,args,newTarget) as FileReader;
  let input:Blob|undefined;
  const readArrayBuffer=reader.readAsArrayBuffer;
  reader.readAsArrayBuffer=function(blob:Blob){input=blob;return readArrayBuffer.call(this,blob)};
  for(const name of ["loadstart","load","error","abort"] as const)reader.addEventListener(name,()=>{
   const result=reader.result;
   record(`reader-${name}`,{bytes:result instanceof ArrayBuffer?result.byteLength:typeof result==="string"?result.length:null,error:reader.error?.name??null});
   if(name==="load"&&input&&result instanceof ArrayBuffer){
    const file=input;
    void crypto.subtle.digest("SHA-256",result).then(hash=>record("reader-array-buffer-sha256",{...(file instanceof File?{name:file.name}:{}),bytes:result.byteLength,sha256:Array.from(new Uint8Array(hash),byte=>byte.toString(16).padStart(2,"0")).join("")}));
   }
  });
  return reader;
 }});
 let previous="";
 const observer=new MutationObserver(()=>{
  const status=Array.from(documentRef.querySelectorAll("[role=status],[role=alert]"),element=>(element.textContent??"").trim()).filter(Boolean).join(" | ").slice(0,500);
  if(status&&status!==previous){previous=status;record("status",status)}
 });
 observer.observe(documentRef,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:["role"]});
}
