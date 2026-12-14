import {strict as assert} from "node:assert";
import {createHash} from "node:crypto";
import {constants,createReadStream} from "node:fs";
import {copyFile,chmod,lstat,readFile,realpath,rename} from "node:fs/promises";
import {dirname,isAbsolute,relative,resolve} from "node:path";
import {decodeCargoProvenanceV1,type CargoProvenanceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧾️receipt/🟦️.ts";

export function selectedEncoderV1(receipt:CargoProvenanceV1,manifest:string,target:string):{path:string;sha256:string}{
 assert.equal(receipt.status,0); assert.equal(receipt.cancelled,false); assert.equal(resolve(receipt.manifest),resolve(manifest));
 const candidates=receipt.units.flatMap(unit=>{const message=unit.message as any; if(message?.reason!=="compiler-artifact"||resolve(message.manifest_path??"")!==resolve(manifest)||resolve(message.target?.src_path??"")!==resolve(dirname(manifest),"../catalog-workflow-encode.rs")||message.target?.name!=="catalog-workflow-encoder"||!message.target?.kind?.includes("bin")||typeof message.executable!=="string") return []; return unit.artifacts.filter(a=>a.path===message.executable&&a.sha256!==null);});
 assert.equal(candidates.length,1,"one observed encoder executable required");const a=candidates[0]!;const rel=relative(target,a.path);assert.ok(isAbsolute(a.path)&&rel!==""&&!rel.startsWith("..")&&!isAbsolute(rel),"encoder must be in held target");return {path:a.path,sha256:a.sha256!};
}
const sha=(data:Uint8Array)=>createHash("sha256").update(data).digest("hex");
const fileSha=async(path:string)=>{const h=createHash("sha256");for await(const chunk of createReadStream(path))h.update(chunk as Buffer);return h.digest("hex");};
export async function stageEncoderV1(capturePath:string,held:any,manifest:string,destination:string){
 assert.equal(held.reason,"semio-cargo-held");assert.equal(held.version,1);assert.equal(held.status,0);assert.equal(resolve(held.capture),resolve(capturePath));assert.ok(typeof held.lane==="string"&&held.lane.length>0&&typeof held.target==="string");
 const capture=JSON.parse(await readFile(capturePath,"utf8"));assert.equal(capture.schema,"semio.cargo.capture/v1");assert.equal(capture.version,1);assert.equal(capture.exit?.status,0);assert.equal(capture.exit?.signal,null);assert.ok(capture.observation?.units>0&&capture.graph&&capture.receipt);
 const receiptPath=resolve(capturePath+".receipt.json");assert.equal(resolve(capture.receipt.path),receiptPath);const bytes=await readFile(receiptPath);assert.equal(sha(bytes),capture.receipt.sha256);const provenance=decodeCargoProvenanceV1(bytes.toString("utf8"));
 const selected=selectedEncoderV1(provenance,manifest,held.target),before=await lstat(selected.path,{bigint:true});assert.ok(before.isFile()&&!before.isSymbolicLink()&&before.size>0n&&await realpath(selected.path)===selected.path);assert.equal(await fileSha(selected.path),selected.sha256);
 const temp=destination+".partial";await copyFile(selected.path,temp,constants.COPYFILE_EXCL);await chmod(temp,Number(before.mode)&0o777);assert.equal(await fileSha(temp),selected.sha256);const after=await lstat(selected.path,{bigint:true});for(const key of ["dev","ino","size","mtimeNs","ctimeNs"] as const)assert.equal(after[key],before[key]);await rename(temp,destination);assert.equal(await fileSha(destination),selected.sha256);
 const result={version:1,source:selected.path,encoder:destination,sha256:selected.sha256,capture:resolve(capturePath),receipt:receiptPath,receiptSha256:capture.receipt.sha256,lane:held.lane};return result;
}
