/** 🧾️ Forwards the original child receipt lane for closed validation from this actual child stderr. */
export function nativeDocumentReceiptObserverV1(onSpawn:((pid:number)=>void)|undefined,onReceipt:((pid:number,line:string)=>void)|undefined){
 let pid:number|undefined;
 return{onSpawn:(value:number)=>{pid=value;onSpawn?.(value);},onLine:(line:string,stream:"stdout"|"stderr")=>{
  if(pid!==undefined&&stream==="stderr"&&line.startsWith("[TRACE] native-document-surface"))onReceipt?.(pid,line);
 }};
}
