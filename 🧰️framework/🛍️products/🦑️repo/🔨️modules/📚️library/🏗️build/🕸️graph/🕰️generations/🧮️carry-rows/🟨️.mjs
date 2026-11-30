/** 🧮️ The state a build carries from wave to wave, as rows of the report of retained memory: the owner table with the strings of the edge reads of its owners, the rows each owner is given (ids into the row logs: their bytes are the ids and the rows held beyond them), the names of the returned, dropped and derived owners and the frontier of the membership the waves reuse.
 * @see ../🧪️tests/🌊️wave-retention */
export function carryCollectionsV1(carry,wave){
 const owners=carry.owners??{};let reads=0;
 for(const row of Object.values(owners))if(row.reads)for(const list of Object.values(row.reads))if(Array.isArray(list))reads+=list.length;
 const lists=map=>{let bytes=0;const tails=new Set;for(const list of map.values()){bytes+=list.ids?.byteLength??list.length*160;for(const tail of list.tails??[])if(!tails.has(tail)){tails.add(tail);bytes+=tail.length*160;}}return bytes;};
 const frontier=wave?.live?.frontier,held=(frontier?.members?.length??0)+(frontier?.directories?.length??0),names=(carry.names?.length??0)+carry.derived.size+carry.dropped.size+carry.returned.size;
 return[
  {name:"generation:carry.owners",entries:Object.keys(owners).length,sample:()=>Object.values(owners).slice(0,16)},
  {name:"generation:carry.owners.reads (strings)",entries:reads,bytes:reads*120},
  {name:"generation:carry.upserts (row lists; ids measured, other rows estimated at 160 bytes each)",entries:carry.upserts.size,bytes:lists(carry.upserts)},
  {name:"generation:carry.append (row lists; ids measured, other rows estimated at 160 bytes each)",entries:carry.append.size,bytes:lists(carry.append)},
  {name:"generation:carry.names",entries:names,bytes:names*120},
  {name:"generation:wave.frontier (members and directories)",entries:held,bytes:held*320},
 ];
}

const stubRowV1=row=>({root:row.root,kind:row.kind,targets:row.targets,...(row.nativeRoot?{nativeRoot:row.nativeRoot}:{}),...(row.config?{config:row.config}:{}),...(row.tag?{tag:row.tag}:{}),...(row.reads?{reads:row.reads}:{})});

/** 🧾️ The stub row of every owner of a table, built once and kept for the next wave: a row object that is the same as in the table of the last call keeps its stub, only a new, replaced or dropped owner is rebuilt or removed, so a wave over thousands of owners pays for what it changed and not for the whole graph. The returned `rows` object is new for every call (a holder of the last one never sees a later change) and shares the stubs of the owners that did not change; `source` is the table the rows were built from.
 * @see ../🧪️tests/🧾️stub-rows */
export function stubRowsV1(held,owners){
 const before=held?.source??{},rows={...held?.rows};
 for(const name in before)if(Object.hasOwn(before,name)&&!Object.hasOwn(owners,name))delete rows[name];
 for(const name in owners)if(Object.hasOwn(owners,name)&&(before[name]!==owners[name]||rows[name]===undefined))rows[name]=stubRowV1(owners[name]);
 return{source:owners,rows};
}
