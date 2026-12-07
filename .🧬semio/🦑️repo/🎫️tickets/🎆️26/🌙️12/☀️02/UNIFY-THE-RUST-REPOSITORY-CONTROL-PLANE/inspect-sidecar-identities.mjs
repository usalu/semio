/** 🪪️ Read published scheduler and agent role identities from the enrolled store. */
import {readFileSync} from "node:fs";import {join} from "node:path";import {pathToFileURL} from "node:url";
const root=process.cwd(),framework="🧰️framework/🔨️modules",product="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const {readFleetMachineV1}=await import(pathToFileURL(join(root,product,"🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts")).href);
const {storeGateV1}=await import(pathToFileURL(join(root,framework,"📁️filesystem/🔌️store-gate/🟦️.ts")).href);
const store=readFleetMachineV1(root)?.storeRoot;if(!store)throw Error("No enrolled store");await storeGateV1.settle(store);if(!storeGateV1.open(store))throw Error("Worker store unavailable");
for(const origin of ["g1-server","g1-m03","g1-m06","g1-m14"]){try{const d=JSON.parse(readFileSync(join(store,"v1","origins",origin,"sidecar-code.json"),"utf8"));console.log(JSON.stringify({origin,roles:d.roles}));}catch(e){console.log(JSON.stringify({origin,error:e.message}));}}
