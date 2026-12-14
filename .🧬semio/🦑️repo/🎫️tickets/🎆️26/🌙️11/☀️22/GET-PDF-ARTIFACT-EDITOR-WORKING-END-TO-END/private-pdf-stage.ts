/** 🔏️ Compares a measured raw output with its retained SHA-256. */
export function matchesRawDigest(actual:string,expected:string):boolean{return /^[a-f0-9]{64}$/u.test(expected)&&actual===expected;}

/** 🧾️ Requires the declared private PDF evidence roster. */
export function validPrivatePdfShape(plugin:unknown,raw:number,shards:number):boolean{return plugin==="stdio-pdf"&&(raw===4||raw===6)&&shards===3;}

import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {lstat,readFile,realpath} from "node:fs/promises";
import {join,resolve} from "node:path";
import {isDeepStrictEqual} from "node:util";
import {productFingerprint} from "./browser-fingerprint.ts";
import {privatePdfRoot} from "./pdf-private-root.mjs";
import {pdfCustodyNames,validatePdfCustody} from "./pdf-custody.ts";
import {requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

/** 🔐️ Rechecks private stage, source custody, raw bytes and produced browser fingerprints. */
export async function verifyPrivatePdfStage(generated:string,workspace:string,requested:string){
 const stage=privatePdfRoot(generated,requested),physical=await realpath(generated);
 if(await realpath(stage)!==join(physical,stage.slice(resolve(generated).length+1)))throw Error("Physical private PDF stage required");
 const module=join(stage,"modules","📘️stdio-pdf"),proofPath=join(stage,"verified-components.json");
 if(await realpath(module)!==module || await realpath(proofPath)!==proofPath)throw Error("Physical private PDF outputs required");
 const proofBytes=await readFile(proofPath),proof=JSON.parse(proofBytes.toString("utf8")),raw=proof.rawCustody;
 if(!raw||!Array.isArray(raw.files)||!Array.isArray(proof.components)||!validPrivatePdfShape(proof.pluginId,raw.files.length,proof.components.length))throw Error("Exact private PDF evidence required");
 const directory=privatePdfRoot(generated,raw.directory),receipt=JSON.parse(await readFile(join(directory,"receipt.json"),"utf8")),files=validatePdfCustody(receipt);
 if(await realpath(directory)!==directory||receipt.directory!==directory||receipt.sourceRoot!==raw.sourceRoot||receipt.sourceDigest!==raw.sourceDigest||receipt.observationSha256!==raw.observationSha256||!isDeepStrictEqual(files,raw.files)||!/^[a-f0-9]{64}$/u.test(raw.sourceDigest??"")||!/^[a-f0-9]{64}$/u.test(raw.observationSha256??""))throw Error("Private raw PDF custody differs");
 if((await requireCheckoutSnapshotRootV1(raw.sourceRoot,workspace)).digest!==raw.sourceDigest)throw Error("Private PDF source cut differs");
 for(const row of files){const path=join(directory,row.name),facts=await lstat(path),hash=createHash("sha256");if(!facts.isFile()||facts.isSymbolicLink()||facts.nlink!==1)throw Error("Physical PDF raw component required");for await(const chunk of createReadStream(path))hash.update(chunk);if(!matchesRawDigest(hash.digest("hex"),row.sha256))throw Error("Private PDF raw component changed");}
 const ids=pdfCustodyNames.slice(1,4).map(name=>name.slice(0,-5));
 if(new Set(proof.components.map((row:{base:string})=>row.base)).size!==3||!ids.every(id=>proof.components.some((row:{id:string;base:string;sha256:string})=>row.base===id&&row.id.replaceAll("-","_")+"_component"===id&&/^[a-f0-9]{64}$/u.test(row.sha256))))throw Error("Private PDF shard identity differs");
 if(!proof.files||proof.descriptorSha256!==proof.files["🛂️.descriptor.semio"]||!isDeepStrictEqual(proof.files,await productFingerprint(module)))throw Error("Private PDF browser product differs");
 return {stage,module,proofPath,proofBytes,proof};
}
