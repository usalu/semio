import assert from "node:assert/strict";
import {mkdir,mkdtemp,writeFile,rm} from "node:fs/promises";
import {resolve,join} from "node:path";
import {captureCargoAuthoredObservationsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📋️authored/🟦️.ts";
import {readPhysicalCargoSourceV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/📖️read/🟦️.ts";
import {cargoDiscoveryFingerprintV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🔎️probes/🖋️fingerprint/🟦️.ts";
import {renderWasmPackageManifestV1,readWasmDiscoveryObservationV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/📋️manifest/🟦️.ts";
import {playgroundSurfaceDiscoveryInvalidatedV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️engine/🔎️source/🟦️.ts";

const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");await mkdir(base,{recursive:true});const root=await mkdtemp(join(base,"authored-")),control={signal:new AbortController().signal,remainingMilliseconds:()=>60000,publish:async()=>{},yieldContinuation:async()=>{}};
try{
 const manifest=join(root,"Cargo.toml"),lock=join(root,"Cargo.lock"),config=join(root,".cargo/config.toml");await mkdir(join(root,".cargo"));await writeFile(manifest,"manifest");await writeFile(config,"config");
 const capture=await captureCargoAuthoredObservationsV1({root,workspace:root,cwd:root,manifests:[manifest],args:["build","--config",config]},control,(path,maximumBytes)=>readPhysicalCargoSourceV1(path,{version:1,root,expectedBytes:null,maximumBytes,remainingFiles:1},control));
 const fingerprint=await cargoDiscoveryFingerprintV1(root,capture.probes,control),text=renderWasmPackageManifestV1({name:"fixture",files:["fixture.js"]},fingerprint,1048576),observation=readWasmDiscoveryObservationV1(JSON.parse(text).semioWasmDiscovery);
 assert.equal(await playgroundSurfaceDiscoveryInvalidatedV1(root,observation,control),false);
 for(const [path,changed,original] of [[manifest,"MANIFEST","manifest"],[config,"CONFIG","config"]]){await writeFile(path,changed);assert.equal(await playgroundSurfaceDiscoveryInvalidatedV1(root,observation,control),true);await writeFile(path,original);}
 await writeFile(lock,"");assert.equal(await playgroundSurfaceDiscoveryInvalidatedV1(root,observation,control),true);
 console.log("authored Cargo metadata invalidation checks passed");
}finally{await rm(root,{recursive:true,force:true});}
