import {closeSync,constants,fstatSync,lstatSync,openSync,readSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join} from "node:path";
import type {CheckoutSnapshotBindingV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

/** 🧷️ Reads the authenticated binding receipt a bound runtime clone holds beside itself: the physical file whose sha256 the issuing parent named over its private channel.
 * @see ../../../../../🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts the writer of the receipt */
export function readHeldBindingProjectionV1(executionRoot:string,bindingDigest:string):readonly CheckoutSnapshotBindingV1[]{
 const receipt=join(dirname(executionRoot),"binding.json"),info=lstatSync(receipt,{bigint:true});if(!info.isFile()||info.isSymbolicLink()||info.size>8388608n||info.nlink!==1n)throw Error("Physical bounded binding receipt required");const fd=openSync(receipt,constants.O_RDONLY|(constants.O_NOFOLLOW??0)|(constants.O_NONBLOCK??0)),bytes=Buffer.alloc(Number(info.size));try{const same=(row:typeof info)=>row.isFile()&&row.dev===info.dev&&row.ino===info.ino&&row.size===info.size&&row.mtimeNs===info.mtimeNs&&row.nlink===1n;if(!same(fstatSync(fd,{bigint:true})))throw Error("Exact binding receipt required");let offset=0;while(offset<bytes.length){const count=readSync(fd,bytes,offset,bytes.length-offset,offset);if(!count)throw Error("Complete binding receipt required");offset+=count;}if(!same(fstatSync(fd,{bigint:true}))||!same(lstatSync(receipt,{bigint:true})))throw Error("Stable binding receipt required");}finally{closeSync(fd);}if(createHash("sha256").update(bytes).digest("hex")!==bindingDigest)throw Error("Authenticated binding receipt required");return JSON.parse(bytes.toString("utf8")) as readonly CheckoutSnapshotBindingV1[];
}
