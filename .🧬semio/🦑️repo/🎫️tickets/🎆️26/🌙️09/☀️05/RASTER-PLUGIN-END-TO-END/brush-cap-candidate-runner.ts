import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
const root=import.meta.dir;
const guest=join(root,"🗑️generated","raster-guest-continuation-web");
const base="semio_hub_raster_component";
const manifestPath=process.env.RASTER_CAP_RECEIPT;
const sourceExpected=process.env.RASTER_CAP_SOURCE_SHA256;
assert(manifestPath && sourceExpected,"Supply RASTER_CAP_RECEIPT and RASTER_CAP_SOURCE_SHA256 from the candidate build receipt");
const receipt=JSON.parse(await readFile(manifestPath,"utf8")) as Record<string,string>;
const hash=async(path:string)=>{const h=createHash("sha256");for await(const chunk of createReadStream(path))h.update(chunk);return h.digest("hex");};
for(const suffix of [".js",".core.wasm",".core2.wasm",".core3.wasm"]){const name=base+suffix;assert.match(receipt[name]??"",/^[a-f0-9]{64}$/);const actual=await hash(join(guest,name));assert.equal(actual,receipt[name],`Candidate mismatch: ${name}`);console.log("[CAP IDENTITY]",name,actual);}
const frontend=join(root,"../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx");
assert.equal(await hash(frontend),sourceExpected,"Editor source differs from verified identity");console.log("[CAP IDENTITY] editor",sourceExpected);
assert.equal(process.argv[2],"http://localhost:6173","Use the clean stock-guest preview on 6173");
for(const suffix of [".js",".core.wasm",".core2.wasm",".core3.wasm"]){const name=base+suffix;const response=await fetch("http://localhost:6173/"+encodeURI("🔌️plugin-modules/🖨️raster/"+name));assert(response.ok && response.body,`Preview missing ${name}`);const digest=createHash("sha256");for await(const chunk of response.body)digest.update(chunk);const actual=digest.digest("hex");assert.equal(actual,receipt[name],`Preview guest mismatch: ${name}`);console.log("[CAP HTTP IDENTITY]",name,actual);}
delete process.env.RASTER_TEST_GUEST_PACKAGE;process.env.RASTER_CAP_ARCHIVE="1";process.env.RASTER_CAP_WIRE_PROOF="1";process.env.RASTER_CAP_SOURCE_STROKE="1";process.env.RASTER_BROWSER_HEADED="1";
await import("./brush-cap-browser.ts");
