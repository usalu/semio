import {createHash} from "node:crypto";
import {lstatSync,realpathSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import {blake3Hex} from "@semio-tech/framework-hash";
import {readStableBuildFile} from "../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🧊️stable-file/🟦️.ts";
import {trustedBootstrapWriteNew} from "../../🟦️.ts";
import type {GroupedPluginModuleFileV1} from "../🟦️.ts";

const maxBytes=64*1024*1024;
function physicalRoot(root:string):void {const stat=lstatSync(root);if(!stat.isDirectory()||stat.isSymbolicLink()||realpathSync(root)!==resolve(root))throw Error("Canonical physical private blob root required");}
function physicalBytes(root:string,row:GroupedPluginModuleFileV1,check:()=>void):Uint8Array {
 if(!/^[a-f0-9]{64}$/u.test(row.sha256)||!/^[a-f0-9]{64}$/u.test(row.blake3)||!Number.isSafeInteger(row.byteLength)||row.byteLength<1||row.byteLength>maxBytes)throw Error("Bounded content address required");
 const path=join(root,row.sha256),stat=lstatSync(path);if(!stat.isFile()||stat.isSymbolicLink()||realpathSync(path)!==path)throw Error("Physical content-addressed blob required");const bytes=readStableBuildFile(path,row.byteLength,{remaining:row.byteLength},check);if(bytes.byteLength!==row.byteLength||createHash("sha256").update(bytes).digest("hex")!==row.sha256||blake3Hex(bytes)!==row.blake3)throw Error("Grouped blob differs from content address");return bytes;
}
/** 🔎️ Rechecks physical blob bytes; callers must separately validate source and receipt authority. */
export function verifyGroupedModuleBlobsV1(files:readonly GroupedPluginModuleFileV1[],root:string,check:()=>void):void {
 physicalRoot(root);if(!Array.isArray(files)||files.length<1||files.length>256)throw Error("Bounded grouped blobs required");const checked=new Map<string,GroupedPluginModuleFileV1>();for(const row of files){check();const old=checked.get(row.sha256);if(old){if(old.blake3!==row.blake3||old.byteLength!==row.byteLength)throw Error("Conflicting grouped blob identity");continue;}physicalBytes(root,row,check);checked.set(row.sha256,row);}check();
}
/** 📦️ Stages already-verified bytes into an existing private content-addressed directory. */
export function stageGroupedModuleBlobsV1(files:readonly GroupedPluginModuleFileV1[],bytes:ReadonlyMap<string,Uint8Array>,root:string,check:()=>void):void {
 physicalRoot(root);if(!Array.isArray(files)||files.length<1||files.length>256||bytes.size!==files.length)throw Error("Exact grouped asset set required");const names=new Set<string>();for(const row of files){check();if(names.has(row.path))throw Error("Distinct grouped asset paths required");names.add(row.path);const data=bytes.get(row.path);if(!data||data.byteLength!==row.byteLength||data.byteLength<1||data.byteLength>maxBytes||createHash("sha256").update(data).digest("hex")!==row.sha256||blake3Hex(data)!==row.blake3)throw Error("Grouped asset differs from content address");if(!existsSync(join(root,row.sha256)))trustedBootstrapWriteNew(join(root,row.sha256),data,check);physicalBytes(root,row,check);}verifyGroupedModuleBlobsV1(files,root,check);
}
