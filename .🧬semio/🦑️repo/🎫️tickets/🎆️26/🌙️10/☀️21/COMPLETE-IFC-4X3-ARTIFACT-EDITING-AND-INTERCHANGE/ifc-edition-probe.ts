export class IfcProbeEncodingError extends Error {
 constructor(){super("Invalid IFC UTF-8");this.name="IfcProbeEncodingError";}
}
export interface IfcProbeControl {signal?:AbortSignal;progress?:(completed:number,total:number)=>void}

/** 🧭 Probe source prefixes with the existing complete header parser. */
export async function probeIfcEdition<T>(source:Blob,detect:(text:string)=>T,control:IfcProbeControl={}):Promise<T>{
 if(!Number.isSafeInteger(source.size)||source.size<0)throw new Error("ifc.edition.source-size");
 const size=source.size;let end=Math.min(size,65536),last:unknown;
 for(;;){
  control.signal?.throwIfAborted();
  const bytes=new Uint8Array(await source.slice(0,end).arrayBuffer());
  control.signal?.throwIfAborted();control.progress?.(end,size);control.signal?.throwIfAborted();
  let text:string;
  try{text=new TextDecoder("utf-8",{fatal:true}).decode(bytes,{stream:end<size});}
  catch(failure){if(failure instanceof TypeError)throw new IfcProbeEncodingError();throw failure;}
  try{const result=detect(text);control.signal?.throwIfAborted();return result;}
  catch(failure){
   last=failure;control.signal?.throwIfAborted();
   if(!(failure instanceof Error))throw failure;
   if(failure.message==="part21: work limit"||failure.message==="Unsupported or ambiguous FILE_SCHEMA")throw failure;
   const offset=/ at (\d+)$/u.exec(failure.message);
   if(end===size||offset && Number(offset[1])<text.length-16)throw failure;
  }
  await new Promise<void>(resolve=>setTimeout(resolve,0));control.signal?.throwIfAborted();
  const next=Math.min(size,Math.max(end+1,end*2));if(next===end)throw last;end=next;
 }
}
