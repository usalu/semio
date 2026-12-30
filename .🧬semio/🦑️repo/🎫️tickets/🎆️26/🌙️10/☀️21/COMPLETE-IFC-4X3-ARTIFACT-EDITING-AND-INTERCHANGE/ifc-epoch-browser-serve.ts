import { serveStaticSite, closeStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import { resolve } from "node:path";
import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
const root=resolve(import.meta.dirname,"🗑️generated/ifc-epoch-browser-page");
const sha=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const manifest=await readFile(resolve(root,"manifest.json"));
assert.equal(sha(manifest),"c16e042359bb389cc3c3c429eeda2a29528b8999a32f9b78518425e1cd20b1cb");
for(const row of JSON.parse(manifest.toString("utf8")).files){
 assert.ok(/^(index\.html|acceptance\.js|vectors\.json|edition-session\.js|edition-worker\.js)$/.test(row.path));
 const bytes=await readFile(resolve(root,row.path));assert.equal(bytes.length,row.bytes);assert.equal(sha(bytes),row.sha256);
}
const {server,origin}=await serveStaticSite(root);
console.log(origin+"/index.html");
for(const signal of ["SIGINT","SIGTERM"] as const) process.once(signal,()=>{void closeStaticSite(server);});
