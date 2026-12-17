import {readFileSync} from "node:fs";
import {hostname} from "node:os";
import {machinePathV1} from "../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

const MAXIMUM=64;
export type Environment=Readonly<Record<string,string|undefined>>;

/** ✅️ Whether a text is an origin: `^[a-z][a-z0-9-]{0,63}$`. */
export const validOrigin=(text:string):boolean=>/^[a-z][a-z0-9-]{0,63}$/u.test(text);

/** 🪪️ Whether a text is a blocker id: `^[a-z][a-z0-9-]{0,63}-[1-9][0-9]*$`, an origin and the sequence of its report event. */
export const validId=(text:string):boolean=>/^[a-z][a-z0-9-]{0,63}-[1-9][0-9]*$/u.test(text);

/** 🧼️ A host name as an origin: lowercase, anything but `[a-z0-9]` becomes `-`, a leading non-letter gets an `h-` prefix. */
export function normalizeHost(host:string):string{
 const mapped=[...host.trim().toLowerCase()].map(character=>/[a-z0-9]/u.test(character)?character:"-").join("").replace(/^-+|-+$/gu,"");
 const prefixed=/^[a-z]/u.test(mapped)?mapped:`h-${mapped}`,cut=[...prefixed].slice(0,MAXIMUM).join("").replace(/-+$/u,"");
 return cut===""||cut==="h"?"unknown":cut;
}

function host(environment:Environment):string{
 const named=["HOSTNAME","COMPUTERNAME","HOST"].map(key=>environment[key]).find(value=>value!==undefined&&value.trim()!=="");
 const read=():string|undefined=>{try{const text=readFileSync("/etc/hostname","utf8");return text.trim()===""?undefined:text;}catch{return undefined;}};
 return normalizeHost(named??read()??hostname());
}

/** 🧭️ `SEMIO_FLEET_ORIGIN`, else `originId` of the machine file `.cache/f/machine.json` (routed like every machine state path), else the normalized host name. @see 🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts */
export function origin(root:string,environment:Environment=process.env):string{
 let configured:unknown;
 try{configured=(JSON.parse(readFileSync(machinePathV1(root,".cache","f","machine.json"),"utf8")) as {originId?:unknown}).originId;}catch{}
 const declared=environment.SEMIO_FLEET_ORIGIN;
 if(declared!==undefined&&validOrigin(declared))return declared;
 return typeof configured==="string"&&validOrigin(configured)?configured:host(environment);
}
