import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtemp,mkdir,rm,writeFile} from "node:fs/promises";
import {blake3} from "@noble/hashes/blake3.js";
import fixture from "./🔣️.json" with {type:"json"};
const base=`${process.cwd()}/🌎️hub/🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🧩️grouped-module`;
const {readGroupedPluginModuleV1}=await import(`${base}/🟦️.ts`);
const {verifyGroupedModuleBlobsV1}=await import(`${base}/📦️physical/🟦️.ts`);

test("shared grouped manifest and real blobs match independent hashes",async()=>{
 const {manifest,record,contents,expected,transport}=fixture,bytes=Buffer.from(`${JSON.stringify(manifest)}\n`),sha=b=>createHash("sha256").update(b).digest("hex"),b3=b=>Buffer.from(blake3(b)).toString("hex");
 expect(bytes.length).toBe(record.byteLength);expect(sha(bytes)).toBe(record.sha256);expect(b3(bytes)).toBe(record.blake3);
 const wanted={pluginId:transport.pluginId,packageId:transport.packageId,version:expected.version,sourceCutDigest:transport.sourceCutDigest,descriptorSha256:transport.descriptor.sha256,defaultComponent:expected.defaultComponent,factories:expected.factories};expect(readGroupedPluginModuleV1(manifest,wanted).files).toEqual(expected.files);
 const parent=`${process.cwd()}/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated`;await mkdir(parent,{recursive:true});const dir=await mkdtemp(`${parent}/grouped-module-`);
 try{for(const [hash,base64] of Object.entries(contents))await writeFile(`${dir}/${hash}`,Buffer.from(base64,"base64"));verifyGroupedModuleBlobsV1(manifest.files,dir,()=>{});expect(manifest.files.length).toBeGreaterThan(10);for(const row of manifest.files){const blob=Buffer.from(contents[row.sha256],"base64");expect(sha(blob)).toBe(row.sha256);expect(b3(blob)).toBe(row.blake3);}await writeFile(`${dir}/${manifest.files[0].sha256}`,"tampered");expect(()=>verifyGroupedModuleBlobsV1(manifest.files,dir,()=>{})).toThrow();}finally{await rm(dir,{recursive:true,force:true});}
});
