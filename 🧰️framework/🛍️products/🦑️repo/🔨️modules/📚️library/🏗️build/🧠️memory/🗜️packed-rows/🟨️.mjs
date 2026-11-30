import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {createArenaStringTableV1,createRowTableV1} from "../../👁️observation/🔢️row-table/🟨️.mjs";

/** 🗜️ The declared memory law of the packed owner rows: the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const PACKED_ROW_LAW_V1=Object.freeze(structuredClone(schema.definitions.Law.const));

/** 🗜️ Creates a row store that never clears: typed-array columns and one text table, equal rows are one number, and a row object exists only while a caller holds the answer of `unpack`.
 * @see ../../👁️observation/🔢️row-table/🟨️.mjs */
export function createPackedRowStoreV1(){
 const table=createRowTableV1({strings:createArenaStringTableV1()});
 return Object.freeze({put:table.put,unpack:table.unpack,kindOf:table.kindOf,pathOf:table.pathOf,size:table.size,stats:table.stats});
}

let shared;
/** 🗜️ The one row store of this process: every memo that packs rows shares it, so a row that two memos hold is stored once.
 * @see ./🧪️tests/🟦️.ts */
export function sharedPackedRowStoreV1(){return shared??=createPackedRowStoreV1();}

/** 🗜️ Packs a list of observation rows as numbers of `store`: the answer reads the rows back as a fresh array made from the columns (one weak reference per list, none per row, so a reader that keeps the array keeps the same instances and one that does not leaves nothing behind), and asks whether a row names a path without making any row. Undefined when a row cannot be packed.
 * @see ./🧪️tests/🟦️.ts */
export function packRowListV1(store,rows){
 if(!Array.isArray(rows))return undefined;
 let ids;
 try{ids=new Uint32Array(rows.length);for(let at=0;at<rows.length;at++){const row=rows[at];ids[at]=store.put(row.kind,row.path,row.fact);}}catch{return undefined;}
 let view;
 return Object.freeze({
  length:ids.length,
  rows(){let live=view?.deref();if(live===undefined){live=new Array(ids.length);for(let at=0;at<ids.length;at++)live[at]=store.unpack(ids[at]);view=new WeakRef(live);}return live;},
  some(test){for(let at=0;at<ids.length;at++)if(test(store.kindOf(ids[at]),store.pathOf(ids[at])))return true;return false;},
 });
}
