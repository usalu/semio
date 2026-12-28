import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
import{closeSync,openSync,readSync,unlinkSync,writeSync}from"node:fs";
import{randomUUID}from"node:crypto";
import{join}from"node:path";
import{createScratchDirectoryV1,removeScratchDirectoryV1}from"../../../../../../../../🔨️modules/🏃️process/🧹️scratch/🟦️.ts";
import{packRowListV1,type PackedRowListV1,type PackedRowStoreV1}from"../../../🧠️memory/🗜️packed-rows/🟨️.mjs";
import{encodeSharedListsV1,parseSharedListsV1}from"../🫙️shared-lists/🟦️.ts";

/** 📚️ An owner memo entry whose facts the pages may keep out of the heap: the facts are resident (an object) or paged out (`undefined`), the rows are packed as numbers of a never-clearing row store when the pages have one (the `rows` of the entry then reads a fresh array of rows made from the columns, kept weakly), else they stay resident because every hit verifies them. */
export type PagedOwnerEntryV1={facts:unknown;readonly rows:readonly unknown[]};

/** 📚️ The paged store of the owner facts of one process: every admitted entry is written once to an append-only page file, the resident facts are bounded by a character budget (least recently used first), and a paged-out entry is read back whole by its offset. The memo stays a cache: when the page file cannot be written the entry simply stays resident.
 * @see ../🟦️.ts */
export type OwnerFactsPagesV1={
  admit(entry:PagedOwnerEntryV1):void;
  facts(entry:PagedOwnerEntryV1):unknown;
  text(entry:PagedOwnerEntryV1):string|undefined;
  release(entry:PagedOwnerEntryV1):void;
  rowCount(entry:PagedOwnerEntryV1):number|undefined;
  rowIds(entry:PagedOwnerEntryV1):Uint32Array|undefined;
  stableIdentity(entry:PagedOwnerEntryV1):object|undefined;
  references(entry:PagedOwnerEntryV1,test:(kind:string,path:string)=>boolean):boolean|undefined;
  stats():{resident:number;residentCharacters:number;paged:number;pageBytes:number;packedEntries:number;packedRows:number};
  close():void;
};

type PageV1={readonly offset:number;readonly bytes:number;readonly characters:number};

/** 🧮️ The resident character budget a heap budget affords the owner facts: a share of the heap, divided by the heap bytes one character of facts costs once parsed.
 * @see ../../../🧠️memory/♻️recycle/🧬️schema/🔣️.json */
export function ownerFactsResidentCharactersV1(heapMegabytes:number,heapDivisor:number,bytesPerCharacter:number):number{
  return Math.max(1,Math.floor(heapMegabytes*1048576/heapDivisor/bytesPerCharacter));
}

/** 🏗️ Creates pages lazily in process-owned managed scratch unless a directory is supplied; the file is unlinked while open where supported, and the file and owned directory are removed when the pages close or the process exits.
 * @see ./🧪️tests/🟦️.ts */
export function createOwnerFactsPagesV1(options:{residentCharacters:number;maximumPageBytes:number;directory?:string;rows?:PackedRowStoreV1}):OwnerFactsPagesV1{
  const pages=new WeakMap<PagedOwnerEntryV1,PageV1>(),resident=new Map<PagedOwnerEntryV1,number>(),packed=new WeakMap<PagedOwnerEntryV1,PackedRowListV1>();
  let packedEntries=0,packedRows=0,file:number|undefined,path:string|undefined,ownedDirectory:string|undefined,end=0,residentCharacters=0,paged=0,broken=false,exitHook:(()=>void)|undefined;
  const open=():number|undefined=>{
    if(file!==undefined||broken)return file;
    try{
      const directory=options.directory??(ownedDirectory=createScratchDirectoryV1("owner-facts"));
      const pagePath=join(directory,"semio-owner-facts-"+process.pid+"-"+randomUUID()+".pages");
      file=openSync(pagePath,"wx+",0o600);
      path=pagePath;
      if(process.platform!=="win32"){unlinkSync(path);path=undefined;}
      exitHook=()=>close();process.once("exit",exitHook);
    }catch{broken=true;close();}
    return file;
  };
  const close=()=>{
    if(file!==undefined){try{closeSync(file);}catch{}file=undefined;}
    if(path!==undefined){try{unlinkSync(path);}catch{}path=undefined;}
    if(ownedDirectory!==undefined){try{removeScratchDirectoryV1(ownedDirectory);}catch{}ownedDirectory=undefined;}
    if(exitHook!==undefined){process.removeListener("exit",exitHook);exitHook=undefined;}
  };
  const write=(text:string,slots:number):PageV1|undefined=>{
    const descriptor=open();if(descriptor===undefined)return undefined;
    const bytes=Buffer.from(text);
    if(end+bytes.length>options.maximumPageBytes)return undefined;
    try{for(let at=0;at<bytes.length;)at+=writeSync(descriptor,bytes,at,bytes.length-at,end+at);}catch{broken=true;return undefined;}
    const page={offset:end,bytes:bytes.length,characters:text.length+slots};end+=bytes.length;paged++;return page;
  };
  const readText=(page:PageV1):string=>{
    const buffer=Buffer.allocUnsafe(page.bytes);
    for(let at=0;at<page.bytes;){const count=readSync(file!,buffer,at,page.bytes-at,page.offset+at);if(!count)throw refuseBuildV1("failed","graph.incomplete-owner-facts-page");at+=count;}
    return buffer.toString("utf8");
  };
  const read=(page:PageV1):unknown=>parseSharedListsV1(readText(page));
  const pack=(entry:PagedOwnerEntryV1)=>{
    if(options.rows===undefined||packed.has(entry))return;
    const list=packRowListV1(options.rows,entry.rows);if(list===undefined)return;
    try{Object.defineProperty(entry,"rows",{configurable:true,enumerable:true,get:()=>list.rows()});}catch{return;}
    packed.set(entry,list);packedEntries++;packedRows+=list.length;
  };
  const drop=(entry:PagedOwnerEntryV1)=>{const size=resident.get(entry);if(size!==undefined){resident.delete(entry);residentCharacters-=size;}};
  const evict=(keep?:PagedOwnerEntryV1)=>{
    for(const [entry,size] of resident){
      if(residentCharacters<=options.residentCharacters)return;
      if(entry===keep||!pages.has(entry))continue;
      resident.delete(entry);residentCharacters-=size;entry.facts=undefined;
    }
  };
  return{
    admit(entry){
      drop(entry);pack(entry);
      let text:string|undefined,slots=0;
      try{const encoded=encodeSharedListsV1(entry.facts);text=encoded.text;slots=encoded.slots;}catch{text=undefined;}
      if(typeof text!=="string")return;
      let page=pages.get(entry);
      if(page===undefined){page=write(text,slots);if(page!==undefined)pages.set(entry,page);}
      const characters=text.length+slots;
      if(page!==undefined&&characters>options.residentCharacters){entry.facts=undefined;return;}
      resident.set(entry,characters);residentCharacters+=characters;
      evict(entry);
    },
    facts(entry){
      if(entry.facts!==undefined){const size=resident.get(entry);if(size!==undefined){resident.delete(entry);resident.set(entry,size);}return entry.facts;}
      const page=pages.get(entry);if(page===undefined)return undefined;
      const value=read(page);
      if(page.characters>options.residentCharacters)return value;
      entry.facts=value;resident.set(entry,page.characters);residentCharacters+=page.characters;evict(entry);return value;
    },
    text(entry){
      const page=pages.get(entry);if(page!==undefined)try{return readText(page);}catch{}
      if(entry.facts===undefined)return undefined;
      try{return JSON.stringify(entry.facts);}catch{return undefined;}
    },
    release(entry){drop(entry);pages.delete(entry);const list=packed.get(entry);if(list!==undefined){packed.delete(entry);packedEntries--;packedRows-=list.length;}},
    rowCount(entry){return packed.get(entry)?.length;},
    rowIds(entry){return packed.get(entry)?.ids;},
    stableIdentity(entry){return packed.has(entry)?pages.get(entry):undefined;},
    references(entry,test){return packed.get(entry)?.some(test);},
    stats(){return{resident:resident.size,residentCharacters,paged,pageBytes:end,packedEntries,packedRows};},
    close,
  };
}
