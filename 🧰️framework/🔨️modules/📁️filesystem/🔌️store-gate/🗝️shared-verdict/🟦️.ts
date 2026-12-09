import {mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const ACCESS=new Set(["ok","missing","denied","waiting-for-consent","stalled"]);
/** 🗝️ A verdict of one probe as another process of this machine wrote it. */
export type SharedVerdictV1=Readonly<{access:string;atMs:number}>;
/** 🗝️ Where the verdicts of this machine are shared between processes. */
export type SharedVerdictPortV1=Readonly<{read(store:string):SharedVerdictV1|undefined;write(store:string,verdict:SharedVerdictV1):void}>;

/** 🏷️ The file of one store: every run of characters other than letters and digits becomes one underscore, the last 120 characters are kept. */
export const sharedVerdictFileNameV1=(store:string):string=>store.replace(/[^A-Za-z0-9]+/gu,"_").slice(-120)+".json";

/** ⚖️ Adopts a verdict of another process only while it is a known refusal (never `ok`) younger than the shared limit and not from the future: a store that does not answer costs one probe per machine and not one per process, but whether a volume may be opened depends on the consent of the process that asks (macOS holds the opens of a network volume per responsible process), so an `ok` of a neighbour never lets this process touch the store and only its own probe does. */
export const sharedVerdictAdoptableV1=(verdict:SharedVerdictV1,nowMs:number,limitMilliseconds:number=schema.definitions.Policy.const.sharedVerdictMilliseconds):boolean=>verdict.access!=="ok"&&ACCESS.has(verdict.access)&&nowMs-verdict.atMs>=0&&nowMs-verdict.atMs<limitMilliseconds;

/** 🗝️ The verdict files under the temporary directory (`SEMIO_STORE_VERDICT_DIRECTORY` replaces it): ephemeral, local-only, written atomically, and never a reason to fail. */
export function fileSharedVerdictPortV1(directory:string=process.env.SEMIO_STORE_VERDICT_DIRECTORY??join(tmpdir(),"semio-store-verdict")):SharedVerdictPortV1{
 return Object.freeze({
  read(store){
   try{const value=JSON.parse(readFileSync(join(directory,sharedVerdictFileNameV1(store)),"utf8")) as {version?:unknown;store?:unknown;access?:unknown;atMs?:unknown};
    return value.version===1&&value.store===store&&typeof value.access==="string"&&Number.isFinite(value.atMs)?{access:value.access,atMs:value.atMs as number}:undefined;}catch{return undefined;}
  },
  write(store,verdict){
   try{
    mkdirSync(directory,{recursive:true});
    const file=join(directory,sharedVerdictFileNameV1(store)),staged=`${file}.${process.pid}.tmp`;
    writeFileSync(staged,JSON.stringify({version:1,store,access:verdict.access,atMs:verdict.atMs}));
    renameSync(staged,file);
   }catch{}
  },
 });
}
