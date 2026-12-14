import {test} from "bun:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {readWasmDiscoveryObservationV1,renderWasmPackageManifestV1} from "../🟦️.ts";

const fixture=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8"));
const digest=createHash("sha256").update(JSON.stringify({version:1,rows:fixture.observations})).digest("hex"),discovery={version:1 as const,sha256:digest,paths:2,rows:fixture.observations};

test("manifest records exact bounded admitted discovery without changing the package roster",()=>{
 const text=renderWasmPackageManifestV1(fixture.base,discovery,1048576),result=JSON.parse(text);
 assert.deepEqual(result.files,fixture.base.files);assert.deepEqual(result.semioWasmDiscovery,{version:1,coverage:"admitted-discovery-only",sha256:digest,absent:1,rows:fixture.observations});
 assert.deepEqual(readWasmDiscoveryObservationV1(result.semioWasmDiscovery),result.semioWasmDiscovery);
});

test("unavailable or over-budget observations never issue a partial receipt",()=>{
 const base={...fixture.base,semioWasmDiscovery:{forged:true}},none=JSON.parse(renderWasmPackageManifestV1(base,undefined,1048576));assert.equal("semioWasmDiscovery" in none,false);
 const limited=JSON.parse(renderWasmPackageManifestV1(base,discovery,Buffer.byteLength(JSON.stringify(fixture.base))+100));assert.equal("semioWasmDiscovery" in limited,false);
 assert.throws(()=>renderWasmPackageManifestV1(base,discovery,1),/manifest exceeds/);
});

test("reader rejects forged, incomplete or unportable evidence",()=>{
 const valid=JSON.parse(renderWasmPackageManifestV1(fixture.base,discovery,1048576)).semioWasmDiscovery;
 assert.equal(readWasmDiscoveryObservationV1(undefined),undefined);
 for(const value of [null,{...valid,sha256:"0".repeat(64)},{...valid,absent:0},{...valid,rows:[...valid.rows].reverse()},{...valid,rows:[...valid.rows,valid.rows[0]]},{...valid,rows:[{path:"../escape",kind:"absent"}]},{...valid,coverage:"complete"},{...valid,unexpected:true}])assert.throws(()=>readWasmDiscoveryObservationV1(value));
});
