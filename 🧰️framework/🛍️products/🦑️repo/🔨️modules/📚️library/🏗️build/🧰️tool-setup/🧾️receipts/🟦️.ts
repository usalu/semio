import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";

/** 🧾️ The authored receipt rule of the tool setup. @see ./🧬️schema/🔣️.json */
export const TOOL_RECEIPT_POLICY_V1=schema.definitions.Policy.const;
const texts=schema.definitions.Texts.const;

/** 🧾️ What one verified tool leaves behind: its identity (id, pin, fingerprint of the located copy), what was found and when. */
export type ToolReceiptV1=Readonly<{version:1;id:string;pin:string;found:string;location:string|null;fingerprint:string;verifiedAtMs:number}>;

/** 🫆️ The fingerprint of one copy of a tool: its size, when its bytes and when its file entry last changed, and which file it is; `undefined` when it cannot be read. Another file of the same size put in its place is another fingerprint even when it carries the old time, because the system alone sets the time of the entry. */
export function toolCopyFingerprintV1(path:string):string|undefined{
 try{const found=statSync(path);return `${found.size}:${Math.trunc(found.mtimeMs)}:${Math.trunc(found.ctimeMs)}:${found.ino}`;}catch{return undefined;}
}

/** 🔎️ What a later run knows about the tool before it looks at it again: the pin it resolved, the fingerprint of the copy where the receipt says it lies (`undefined` when that copy cannot be read) and the clock. */
export type ToolReceiptProbeV1=Readonly<{id:string;pin:string;fingerprint:string|undefined;nowMs:number}>;

/** ✅️ Whether a receipt still vouches for a tool: same id, same pin, same fingerprint, readable copy, not from the future and not older than the maximum age. A pure rule.
 * @see ./🧪️tests/🐍️.py */
export function toolReceiptCurrentV1(receipt:ToolReceiptV1|undefined,probe:ToolReceiptProbeV1,policy:Readonly<{maximumAgeMilliseconds:number}>=TOOL_RECEIPT_POLICY_V1):boolean{
 return receipt!==undefined&&probe.fingerprint!==undefined&&receipt.id===probe.id&&receipt.pin===probe.pin&&receipt.fingerprint===probe.fingerprint&&probe.nowMs>=receipt.verifiedAtMs&&probe.nowMs-receipt.verifiedAtMs<=policy.maximumAgeMilliseconds;
}

/** 🗣️ The line that says a tool was kept by its receipt, in both languages. */
export function toolReceiptKeptLineV1(receipt:ToolReceiptV1,nowMs:number):string{
 const values={tool:receipt.id,found:receipt.found,minutes:Math.max(0,Math.round((nowMs-receipt.verifiedAtMs)/60000))};
 return (["en","de"] as const).map(language=>texts.kept[language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name as keyof typeof values]))).join(" / ");
}

/** 🗄️ Where receipts and queue markers live: one document per tool. */
export type ToolReceiptStoreV1=Readonly<{read(id:string):ToolReceiptV1|undefined;write(receipt:ToolReceiptV1):void;queuedSince(id:string):number|undefined;queue(id:string,sinceMs:number):void;release(id:string):void}>;

const named=(id:string):string=>{if(!/^[a-z0-9][a-z0-9._-]*$/u.test(id))throw refuseBuildV1("failed","tool-setup.unnamed-tool-receipt");return id;};
const keep=(file:string,text:string):void=>{
 mkdirSync(join(file,".."),{recursive:true});
 const temporary=`${file}.${process.pid}.tmp`;
 try{writeFileSync(temporary,text);renameSync(temporary,file);}catch(error){rmSync(temporary,{force:true});throw error;}
};
const load=(file:string,definition:"Receipt"|"Queued"):unknown=>{
 try{const value=JSON.parse(readFileSync(file,"utf8")) as unknown;return validateJsonSchemaSubset(schema.definitions[definition],value,schema).length===0?value:undefined;}catch{return undefined;}
};

/** 🗄️ The receipts in a directory of the machine: atomic writes (a temporary file renamed over the target), documents checked against their schema when read, an unreadable or invalid one is no receipt. */
export function fileToolReceiptStoreV1(directory:string):ToolReceiptStoreV1{
 return Object.freeze({
  read:id=>{const value=load(join(directory,`${named(id)}.json`),"Receipt") as ToolReceiptV1|undefined;return value?.id===id?value:undefined;},
  write:receipt=>{keep(join(directory,`${named(receipt.id)}.json`),JSON.stringify(receipt));},
  queuedSince:id=>{const value=load(join(directory,`${named(id)}.queued.json`),"Queued") as Readonly<{id:string;sinceMs:number}>|undefined;return value?.id===id?value.sinceMs:undefined;},
  queue:(id,sinceMs)=>{keep(join(directory,`${named(id)}.queued.json`),JSON.stringify({version:1,id,sinceMs}));},
  release:id=>{rmSync(join(directory,`${named(id)}.queued.json`),{force:true});},
 });
}
