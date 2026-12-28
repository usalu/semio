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
 window.FileReader=new Proxy(window.FileReader,{construct(target,args,newTarget){
  const reader=Reflect.construct(target,args,newTarget) as FileReader;
  for(const name of ["loadstart","load","error","abort"] as const)reader.addEventListener(name,()=>{
   const result=reader.result;
   record(`reader-${name}`,{bytes:result instanceof ArrayBuffer?result.byteLength:typeof result==="string"?result.length:null,error:reader.error?.name??null});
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
