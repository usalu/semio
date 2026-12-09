/** 📍️ One observation row of a memo: what the inference looked at (`kind`), where (`path`) and what it saw (`fact`). */
export type PathRowV1={kind:string;path:unknown;fact?:unknown};
/** 📍️ A row stored in a memo file: the row itself, or `[kind, directory number, name, fact]` where the directory number indexes the directory table. */
export type StoredRowV1=PathRowV1|readonly [string,number,string,unknown];
/** 📍️ The directory table of one memo: entry `n` is `[parent number or -1, name]`, so the path of a directory is its ancestors' names joined by `/` behind a leading `/`. */
export type PathTableV1=readonly (readonly [number,string])[];

const plain=(row:unknown):row is {kind:string;path:string;fact:unknown}=>{
  if(row===null||typeof row!=="object"||Array.isArray(row))return false;
  const keys=Object.keys(row);
  if(keys.length!==3||keys[0]!=="kind"||keys[1]!=="path"||keys[2]!=="fact")return false;
  const {kind,path}=row as {kind:unknown;path:unknown};
  return typeof kind==="string"&&typeof path==="string"&&path.length>1&&path.charCodeAt(0)===47&&path.charCodeAt(path.length-1)!==47&&!path.includes("//")&&(row as {fact:unknown}).fact!==undefined;
};

/** 📍️ Builds the directory table while rows are encoded: the inventory of the directories every observed path lies in, each stored once. The encoding is lossless: `decodePathRowV1` of an encoded row is the original row, so every digest taken over decoded rows is the digest of the rows as they were observed.
 * @see ../🧠️admission-memo/🟦️.ts */
export function createPathTableBuilderV1(){
  const numbers=new Map<string,number>(),entries:[number,string][]=[];
  const intern=(directory:string):number=>{
    const known=numbers.get(directory);if(known!==undefined)return known;
    const cut=directory.lastIndexOf("/"),parent=cut<=0?-1:intern(directory.slice(0,cut)),number=entries.length;
    entries.push([parent,directory.slice(cut+1)]);numbers.set(directory,number);return number;
  };
  return{
    encode(row:unknown):StoredRowV1{
      if(!plain(row))return row as PathRowV1;
      const cut=row.path.lastIndexOf("/");
      return[row.kind,cut===0?-1:intern(row.path.slice(0,cut)),row.path.slice(cut+1),row.fact];
    },
    table():PathTableV1{return entries;},
  };
}

/** 📍️ Reads the directory table of a memo back into a function from a stored row to the observed row; a stored row that names a directory the table lacks, or a table that is not a tree, is refused with `undefined` (the memo is then a miss). */
export function createPathRowDecoderV1(table:unknown):((stored:unknown)=>PathRowV1|undefined)|undefined{
  if(table===undefined)return stored=>Array.isArray(stored)?undefined:stored as PathRowV1;
  if(!Array.isArray(table))return undefined;
  const paths:string[]=[];
  for(let at=0;at<table.length;at++){
    const entry=table[at];
    if(!Array.isArray(entry)||entry.length!==2||typeof entry[1]!=="string"||!Number.isSafeInteger(entry[0])||entry[0]<-1||entry[0]>=at)return undefined;
    paths.push((entry[0]===-1?"":paths[entry[0]]!)+"/"+entry[1]);
  }
  return stored=>{
    if(!Array.isArray(stored))return stored as PathRowV1;
    const [kind,directory,name,fact]=stored as readonly unknown[];
    if(stored.length!==4||typeof kind!=="string"||typeof name!=="string"||!Number.isSafeInteger(directory)||(directory as number)<-1||(directory as number)>=paths.length)return undefined;
    return{kind,path:((directory as number)===-1?"":paths[directory as number]!)+"/"+name,fact};
  };
}
