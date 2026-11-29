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
  {name:"generation:carry.upserts (row lists)",entries:carry.upserts.size,bytes:lists(carry.upserts)},
  {name:"generation:carry.append (row lists)",entries:carry.append.size,bytes:lists(carry.append)},
  {name:"generation:carry.names",entries:names,bytes:names*120},
  {name:"generation:wave.frontier (members and directories)",entries:held,bytes:held*320},
 ];
}
