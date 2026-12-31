/** 🗂️ The one thing the lock watch asks crates.io: the sparse index file of an outside package whose locked version no local index holds. Only names of lock entries with a crates.io source leave the machine; nothing is downloaded and nothing runs. The files go, in Cargo's cache form, into a Cargo home of the role's own.
 * @see https://doc.rust-lang.org/cargo/reference/registry-index.html */
import {existsSync,mkdirSync,readdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {runtimeParseTomlV1} from "../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";

export type LockGetV1=(url:string,signal:AbortSignal)=>Promise<Readonly<{status:number;etag:string;body:string}>>;

const CRATES=["registry+https://github.com/rust-lang/crates.io-index","sparse+https://index.crates.io/"],FOLDER="index.crates.io-1949cf8c6b5b557f";

/** 🛤️ Where the index keeps the file of a package. */
export function lockIndexPathV1(name:string):string{
 const low=name.toLowerCase();
 return low.length<3?`${low.length}/${low}`:low.length===3?`3/${low[0]}/${low}`:`${low.slice(0,2)}/${low.slice(2,4)}/${low}`;
}

/** 🔎️ Whether one of the homes has this version of this package in its index. */
export function lockIndexedV1(homes:readonly string[],name:string,version:string):boolean{
 return homes.some(home=>{
  const index=join(home,"registry","index");
  return existsSync(index)&&readdirSync(index).filter(folder=>folder.startsWith("index.crates.io-")).some(folder=>{
   try{return readFileSync(join(index,folder,".cache",lockIndexPathV1(name)),"latin1").includes("\0"+version+"\0");}catch{return false;}
  });
 });
}

/** 🙋️ The names to ask for: locked crates.io packages whose version `has` does not know, never a name that a package of our own carries. */
export function lockWantedV1(lock:string,has:(name:string,version:string)=>boolean):readonly string[]{
 const rows=(runtimeParseTomlV1(lock) as {package?:{name:string;version:string;source?:string}[]}).package??[],own=new Set(rows.filter(row=>row.source===undefined).map(row=>row.name));
 return [...new Set(rows.filter(row=>CRATES.includes(row.source??"")&&/^[A-Za-z0-9_-]+$/u.test(row.name)&&!own.has(row.name)&&!has(row.name,row.version)).map(row=>row.name))].sort();
}

/** 🧊️ An index file in the form Cargo caches it. */
export function lockCacheV1(body:string,etag:string):Buffer{
 const rows=body.split("\n").filter(line=>line.trim()!=="").map(line=>`${(JSON.parse(line) as {vers:string}).vers}\0${line}\0`);
 return Buffer.concat([Buffer.from([3,2,0,0,0]),Buffer.from(`${etag}\0${rows.join("")}`,"utf8")]);
}

const get:LockGetV1=async(url,signal)=>{
 const answer=await fetch(url,{signal});
 return {status:answer.status,etag:answer.headers.get("etag")??"",body:await answer.text()};
};

/** 📨️ Fetches the index file of one package into `home`; `false` when the index cannot be reached or does not know it. */
export async function lockFetchIndexV1(home:string,url:string,name:string,signal:AbortSignal,ask:LockGetV1=get):Promise<boolean>{
 try{
  const answer=await ask(`${url}/${lockIndexPathV1(name)}`,signal);
  if(answer.status!==200)return false;
  const index=join(home,"registry","index",FOLDER),file=join(index,".cache",lockIndexPathV1(name));
  mkdirSync(dirname(file),{recursive:true});
  writeFileSync(join(index,"config.json"),JSON.stringify({dl:"https://static.crates.io/crates",api:"https://crates.io"}));
  writeFileSync(file+".new",lockCacheV1(answer.body,answer.etag?"etag: "+answer.etag:"unknown"));
  renameSync(file+".new",file);
  return true;
 }catch{
  signal.throwIfAborted();
  return false;
 }
}
