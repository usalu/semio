/** 🧱 Observation rows `{kind, path, fact}` as three columns: `kinds` (`Uint8Array`, index into a tiny kind table), `paths` and `facts` (`Uint32Array`, ids of a string table). A row costs 9 bytes of resident memory whatever its path and fact; the texts live once in the table (a paged table keeps them in a file). A fact is stored as text with a type tag so every row comes back deep-equal: `s` + the string, `j` + its JSON, `u` for undefined.
 * @see ./🧪️tests/columnar-rows.test.ts */
export function createColumnarRowsV1(strings,{capacity=1024}={}){
 const kindNames=[],kindIds=new Map();
 let kinds=new Uint8Array(capacity),paths=new Uint32Array(capacity),facts=new Uint32Array(capacity),count=0;
 const kindOf=kind=>{let id=kindIds.get(kind);if(id===undefined){if(kindNames.length>=255)throw new RangeError("more than 255 row kinds");id=kindNames.push(kind)-1;kindIds.set(kind,id);}return id;};
 const factText=fact=>fact===undefined?"u":typeof fact==="string"?"s"+fact:"j"+JSON.stringify(fact);
 const factOf=text=>text[0]==="u"?undefined:text[0]==="s"?text.slice(1):JSON.parse(text.slice(1));
 const rowAt=index=>{if(!(index>=0&&index<count))throw new RangeError("row index out of range: "+index);const row={kind:kindNames[kinds[index]],path:strings.at(paths[index])};const fact=factOf(strings.at(facts[index]));if(fact!==undefined)row.fact=fact;return row;};
 return Object.freeze({
  push(row){
   if(count===kinds.length){const k=new Uint8Array(count*2);k.set(kinds);kinds=k;const p=new Uint32Array(count*2);p.set(paths);paths=p;const f=new Uint32Array(count*2);f.set(facts);facts=f;}
   kinds[count]=kindOf(row.kind);paths[count]=strings.intern(row.path);facts[count]=strings.intern(factText(row.fact));return count++;
  },
  rowAt,
  pathIdAt:index=>paths[index],
  kindAt:index=>kindNames[kinds[index]],
  get length(){return count;},
  residentBytes:()=>kinds.byteLength+paths.byteLength+facts.byteLength,
  *[Symbol.iterator](){for(let index=0;index<count;index++)yield rowAt(index);},
 });
}

/** 🔢 The ids of the distinct paths of the rows, in first occurrence order: what a consumer that only needs to know which paths a row set touches reads without any text. */
export function distinctPathIdsV1(rows){const seen=new Set(),out=[];for(let index=0;index<rows.length;index++){const id=rows.pathIdAt(index);if(!seen.has(id)){seen.add(id);out.push(id);}}return out;}
