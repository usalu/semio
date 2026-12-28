import {createHash} from "node:crypto";
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

/** 📦️ A sealed code snapshot as far as its seal names it: digest, age and the sha256 of every file. */
type Sealed=Readonly<{directory:string;digest:string;createdMs:number;files:ReadonlyMap<string,string>}>;
/** 🗒️ Why a sealed snapshot is passed over. */
export type SealedPassV1="missing"|"changed"|"broken";
/** 🧾️ What a launcher asks of the sealed snapshots below `snapshots` of the worktree at `root`: the module `file` (a `/` path relative to the worktree) whose export `run` starts it. */
export type SealedStartRequestV1=Readonly<{root:string;file:string;snapshots:readonly string[];seal:string;run:string;maximumReasonCharacters:number;pass:(reason:SealedPassV1,values:Readonly<Record<string,string>>)=>void}>;

/** 🩹️ The first line of an error, bounded. */
export const sealedCauseV1=(error:unknown,maximum:number):string=>String((error as Error)?.message??error).split("\n")[0]!.slice(0,maximum);

/** 📚️ The sealed code snapshots, newest first; a directory without a readable seal is none. */
function sealedSnapshots(base:string,sealName:string):Sealed[]{
 const found:Sealed[]=[];
 let names:string[];try{names=readdirSync(base);}catch{return found;}
 for(const name of names){
  try{
   const directory=join(base,name),seal=JSON.parse(readFileSync(join(directory,sealName),"utf8"));
   if(!/^[0-9a-f]{64}$/u.test(seal.digest)||!seal.digest.startsWith(name)||typeof seal.createdMs!=="number")continue;
   found.push({directory,digest:seal.digest,createdMs:seal.createdMs,files:new Map(seal.files.map((file:{path:string;sha256:string})=>[file.path,file.sha256]))});
  }catch{}
 }
 return found.sort((left,right)=>right.createdMs-left.createdMs||(left.digest<right.digest?-1:1));
}

/** 🛫️ The one choice of a sealed snapshot that every launcher makes: newest first, each whose module has the hash of its seal, loads and exports `run`; every other one is passed over with its reason. It imports only the system, because a launcher that needs it has nothing else.
 * @see ./🧪️tests/🟦️.test.ts */
export async function*sealedStartsV1<T>(request:SealedStartRequestV1):AsyncGenerator<Readonly<{module:T;digest:string}>>{
 for(const snapshot of sealedSnapshots(join(request.root,...request.snapshots),request.seal)){
  const digest=snapshot.digest.slice(0,12),target=join(snapshot.directory,"files",...request.file.split("/")),sealed=snapshot.files.get(request.file);
  let module:T;
  try{
   if(sealed===undefined){request.pass("missing",{digest,file:request.file});continue;}
   if(createHash("sha256").update(readFileSync(target)).digest("hex")!==sealed){request.pass("changed",{digest,file:request.file});continue;}
   module=await import(pathToFileURL(target).href) as T;
   if(typeof (module as Record<string,unknown>)[request.run]!=="function")throw Error(request.run);
  }catch(error){request.pass("broken",{digest,reason:sealedCauseV1(error,request.maximumReasonCharacters)});continue;}
  yield {module,digest};
 }
}
