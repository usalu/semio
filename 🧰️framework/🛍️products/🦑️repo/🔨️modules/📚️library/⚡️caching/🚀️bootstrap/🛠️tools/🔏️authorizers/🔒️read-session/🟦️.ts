import {AsyncLocalStorage} from "node:async_hooks";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 📏️ The retained file-byte limit for a grouped sealed generation. */
export const NX_AUTHORIZER_GENERATION_MAXIMUM_BYTES_V1=schema.$defs.VerifiedGenerationBudget.const.maximumBytes;

/** 🔒️ What the first observation of a directory in a session found: it is absent, or its entries (a directory or a regular file of that size; links are refused when a listing is read, so none is ever kept). */
export type NxAuthorizerListingV1=Readonly<{absent:true}>|Readonly<{absent?:false;rows:readonly Readonly<{name:string;directory:boolean;size:bigint}>[]}>;
/** 🔒️ What the first look at a path found: nothing there, a directory, a regular file or anything else. */
export type NxAuthorizerKindV1="absent"|"directory"|"file"|"other";
/** 🔒️ One generation of the tree a set of captures observes: the first read of a file (its bytes), the first listing of a directory and the first look at a path (is it there, and what is it) are kept, and every later capture inside the session gets those, so captures taken minutes apart derive from one tree however the live tree moves meanwhile. A capture outside a session reads the live tree as ever. */
export interface NxAuthorizerReadSessionV1{readonly files:Map<string,Promise<Uint8Array>>;readonly directories:Map<string,Promise<Readonly<{device:bigint;inode:bigint}>>>;readonly listings:Map<string,NxAuthorizerListingV1>;readonly kinds:Map<string,NxAuthorizerKindV1>;readonly charge:(bytes:number)=>void;readonly exhausted:()=>boolean}
const sessions=new AsyncLocalStorage<NxAuthorizerReadSessionV1>();
/** 🔒️ A new, empty generation. */
export const createNxAuthorizerReadSessionV1=(maximumBytes:number=Number.MAX_SAFE_INTEGER):NxAuthorizerReadSessionV1=>{
 let used=0,failed=false;
 return {files:new Map(),directories:new Map(),listings:new Map(),kinds:new Map(),charge:bytes=>{if(failed||bytes>maximumBytes-used){failed=true;throw Error("Authorizer generation byte budget exhausted");}used+=bytes;},exhausted:()=>failed};
};
/** 🧹️ Releases the observations retained by a settled read generation. */
export function releaseNxAuthorizerReadSessionV1(session:NxAuthorizerReadSessionV1):void{
 session.files.clear();
 session.directories.clear();
 session.listings.clear();
 session.kinds.clear();
}
/** 🔒️ Runs `body` (and everything it awaits) inside the generation. */
export const withNxAuthorizerReadSessionV1=<T>(session:NxAuthorizerReadSessionV1,body:()=>Promise<T>):Promise<T>=>sessions.run(session,body);
/** 🔒️ The generation the caller runs in, if any. */
export const currentNxAuthorizerReadSessionV1=():NxAuthorizerReadSessionV1|undefined=>sessions.getStore();
/** 🔒️ What kind of thing a path is, looked at once per generation: the first look is kept, a later one inside the session is answered from it. Outside a session it is looked at every time. */
export async function nxAuthorizerKindOfV1(absolute:string,look:()=>Promise<NxAuthorizerKindV1>):Promise<NxAuthorizerKindV1>{
 const session=currentNxAuthorizerReadSessionV1(),known=session?.kinds.get(absolute);
 if(known!==undefined)return known;
 const kind=await look();session?.kinds.set(absolute,session.kinds.get(absolute)??kind);
 return session?.kinds.get(absolute)??kind;
}
