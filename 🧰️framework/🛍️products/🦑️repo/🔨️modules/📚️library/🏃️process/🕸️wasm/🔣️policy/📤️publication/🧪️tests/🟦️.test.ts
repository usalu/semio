import {test} from "bun:test";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {ordinaryWasmDiscoveryRecordV1} from "../🟦️.ts";
import {renderWasmPackageManifestV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️manifest/🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")),workspace=resolve("fixture/live"),snapshot=resolve("fixture/snapshot");
for(const row of fixture.cases)test("ordinary discovery receipt "+row.id,()=>{
 const root=row.source==="live"?workspace:snapshot,bytes=row.source==="live"?fixture.liveLock:fixture.settledLock,lock={path:"Cargo.lock",kind:"file" as const,digest:createHash("sha256").update(bytes).digest("hex"),bytes:Buffer.byteLength(bytes)},rows=[lock],discovery={version:1 as const,sha256:createHash("sha256").update(JSON.stringify({version:1,rows})).digest("hex"),paths:1,rows};
 const allowed=ordinaryWasmDiscoveryRecordV1(workspace,root);assert.equal(allowed,row.record);
 const manifest=JSON.parse(renderWasmPackageManifestV1({name:"fixture"},allowed?discovery:undefined,1048576));assert.equal("semioWasmDiscovery" in manifest,row.record);
 if(!row.record)assert.notEqual(lock.digest,createHash("sha256").update(fixture.liveLock).digest("hex"));
 assert.equal(join(root,"Cargo.lock").startsWith(root),true);
});
