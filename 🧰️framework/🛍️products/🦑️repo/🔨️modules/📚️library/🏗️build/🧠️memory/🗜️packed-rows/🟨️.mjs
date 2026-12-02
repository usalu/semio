import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {createArenaStringTableV1,createRowTableV1} from "../../👁️observation/🔢️row-table/🟨️.mjs";

/** 🗜️ The declared memory law of the packed owner rows: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const PACKED_ROW_LAW_V1=Object.freeze(structuredClone(schema.definitions.Law.const));

/** 🗜️ Creates a row store that never clears: typed-array columns and one text table, equal rows are one number, and a row object exists only while a caller holds the answer of `unpack`.
 * @see ../../👁️observation/🔢️row-table/🟨️.mjs */
export function createPackedRowStoreV1(){
 const table=createRowTableV1({strings:createArenaStringTableV1()});
 return Object.freeze({put:table.put,unpack:table.unpack,row:table.row,kindOf:table.kindOf,pathOf:table.pathOf,size:table.size,stats:table.stats});
}

let shared;
/** 🗜️ The one row store of this process: every memo that packs rows shares it, so a row that two memos hold is stored once.
 * @see ./🧪️tests/🟦️.ts */
export function sharedPackedRowStoreV1(){return shared??=createPackedRowStoreV1();}

/** 🗜️ A list of rows held as numbers of `store`: the answer reads rows back as the live instance of each row (weakly kept, so two lists that name a row hand over one object and a reader that does not keep a row leaves nothing behind), names the numbers (`ids`, for a caller that never needs a row object), reads one row (`at`, or `freshAt` for a row object that no other list shares and nothing keeps weakly), a window of rows (`slice`, the rows of one chunk only), the kind and path of a row without making it (`kindAt`, `pathAt`, `some`) and walks the rows one at a time; `rows()` makes the whole array for a caller that cannot do without it (one weak array per list).
 * @see ./🧪️tests/🟦️.ts */
function viewOfIdsV1(store,ids){
 let view;
 const length=ids.length,at=index=>index>=0&&index<length?store.row(ids[index]):undefined;
 return Object.freeze({
  length,
  ids,
  at,
  freshAt:index=>index>=0&&index<length?store.unpack(ids[index]):undefined,
  kindAt:index=>index>=0&&index<length?store.kindOf(ids[index]):undefined,
  pathAt:index=>index>=0&&index<length?store.pathOf(ids[index]):undefined,
  slice(from=0,to=length){const start=Math.max(0,from),end=Math.min(length,to),out=new Array(Math.max(0,end-start));for(let index=start;index<end;index++)out[index-start]=store.row(ids[index]);return out;},
  rows(){let live=view?.deref();if(live===undefined){live=new Array(length);for(let index=0;index<length;index++)live[index]=store.row(ids[index]);view=new WeakRef(live);}return live;},
  some(test){for(let index=0;index<length;index++)if(test(store.kindOf(ids[index]),store.pathOf(ids[index])))return true;return false;},
  *[Symbol.iterator](){for(let index=0;index<length;index++)yield store.row(ids[index]);},
 });
}

/** 🗜️ Packs a list of observation rows as numbers of `store`. Undefined when a row cannot be packed.
 * @see ./🧪️tests/🟦️.ts */
export function packRowListV1(store,rows){
 if(!Array.isArray(rows))return undefined;
 let ids;
 try{ids=new Uint32Array(rows.length);for(let at=0;at<rows.length;at++){const row=rows[at];ids[at]=store.put(row.kind,row.path,row.fact);}}catch{return undefined;}
 return viewOfIdsV1(store,ids);
}

/** 🗜️ Collects rows one by one as numbers of `store`, a row object never outlives its `push`: the list a streaming reader builds costs four bytes per row over what the store holds for the distinct rows.
 * @see ./🧪️tests/🟦️.ts */
export function createPackedRowListBuilderV1(store){
 let ids=new Uint32Array(1024),length=0;
 return Object.freeze({
  push(kind,path,fact){if(length===ids.length){const grown=new Uint32Array(length*2);grown.set(ids);ids=grown;}ids[length++]=store.put(kind,path,fact);},
  size:()=>length,
  finish:()=>viewOfIdsV1(store,ids.slice(0,length)),
 });
}
