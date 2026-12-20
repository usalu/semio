import {AsyncLocalStorage} from "node:async_hooks";
import {resolve} from "node:path";

type Frame={directory:string;resource:string;live:boolean;parent?:Frame};
const journalFrame=new AsyncLocalStorage<Frame>();

/** 🚧️ Refuses only a causally nested request for a journal writer still held by its ancestor. */
export function requireNoNestedNativeJournalV1(directory:string,resource:string):void{
 const canonical=resolve(directory);for(let frame=journalFrame.getStore();frame;frame=frame.parent)if(frame.live&&frame.directory===canonical&&frame.resource===resource)throw Error(`Nested Native journal acquisition while its original writer is held: ${resource}`);
}

/** 🔒️ Keeps the actual writer scope visible only to its asynchronous descendants until release. */
export async function withNativeJournalWriterScopeV1<T>(directory:string,resource:string,body:()=>Promise<T>):Promise<T>{
 requireNoNestedNativeJournalV1(directory,resource);const frame:Frame={directory:resolve(directory),resource,live:true,parent:journalFrame.getStore()};
 try{return await journalFrame.run(frame,body);}finally{frame.live=false;}
}
