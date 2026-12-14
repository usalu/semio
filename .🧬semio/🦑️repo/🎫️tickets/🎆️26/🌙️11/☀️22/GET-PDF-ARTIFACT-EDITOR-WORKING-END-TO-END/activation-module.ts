import {isAbsolute,join,relative,resolve,sep} from "node:path";

/** 🧭️ Selects the shared PDF module or an explicitly proven cut-scoped module. */
export function selectPdfModule(products:string,requested:string|undefined,proof:boolean,directory:string):string{
 const root=resolve(products);
 if(requested===undefined)return join(root,"browser","prototype","modules",directory);
 const path=resolve(requested),parts=relative(root,path).split(sep);
 if(!proof||!isAbsolute(requested)||path!==requested||parts.length!==6||parts[0]!=="c"||!/^[a-f0-9]{64}$/u.test(parts[1]!)||parts[2]!=="browser"||parts[3]!=="prototype"||parts[4]!=="modules"||parts[5]!==directory)throw Error("Connected PDF module requires proof and exact cut-scoped product custody");
 return path;
}

/** 🧾️ Requires the canonical witness to name a PDF producer and its source fingerprint. */
export function validCutPdfProof(value:unknown):boolean{
 if(!value||typeof value!=="object"||Array.isArray(value))return false;
 const proof=value as {receipt?:{pluginId?:unknown;sourceTreeDigest?:unknown};files?:unknown};
 return proof.receipt?.pluginId==="stdio-pdf"&&typeof proof.receipt.sourceTreeDigest==="string"&&/^[a-f0-9]{64}$/u.test(proof.receipt.sourceTreeDigest)&&!!proof.files&&typeof proof.files==="object"&&!Array.isArray(proof.files)&&Object.keys(proof.files).length>0;
}
