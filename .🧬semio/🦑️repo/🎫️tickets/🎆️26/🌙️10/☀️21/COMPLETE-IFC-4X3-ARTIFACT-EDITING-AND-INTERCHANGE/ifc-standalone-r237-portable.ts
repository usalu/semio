/** 🧵 Stages the selected reinforcing swept-directrix preview. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {files,preimages,updates as directrixUpdates} from "./ifc-selected-directrix-overlay.ts";

export const {app,index:html}=files;
export const build=join(app,"..","build.ts");
export const scope="ifc-standalone-selected-swept-directrix";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
assert.equal(hash(readFileSync(join(import.meta.dirname,"ifc-selected-directrix-overlay.ts"))),"3bb46affaf5d63ec711032f923788cc2f3169cef2cb4a7aa72455ce0eae89dfb");
const postimages=new Map([
  [files.app,"2ddb79b890d2b88ac30da41726ae8bcad98b3fef8d5a1a5d97e756f12a4db374"],
  [files.index,"12263b3549aa5883a010c69050c045e6449aa4655994a0d51a6ce5090502e2b9"],
  [files.sampler,"69f685731a58bb349e727972551a84a1c257478a01eeb6e95ee86a12519853f1"],
  [files.leaf,"7ec340be27894daa5f35392296b9e368ae5edf86ad5e10ddefecfe4906aec760"],
  [files.preview,"d4bf1679d5af1c74a874be4543362ae886791656dedfeb1f1d32f3411b6eab6a"],
]);
export const updates=directrixUpdates();
assert.equal(updates.size,postimages.size);
export const plan=[...updates].map(([path,updated])=>{
  const before=preimages.get(path)??null,after=hash(updated);
  assert.equal(after,postimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after,bytes:Buffer.byteLength(updated)};
});
