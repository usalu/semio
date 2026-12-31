/** 🧩 Resolves an IFC4 wall quantity SET by its declared role. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {wallQuantityProofPath} from "./ifc4-rail-proof-passes.ts";

/** 🧱 Compose the order-independent proof over installed or virtual sources. */
export function quantitySetUpdates(base:ReadonlyMap<string,string>=new Map()):Map<string,string>{
 const updates=new Map(base),source=updates.get(wallQuantityProofPath)??readFileSync(wallQuantityProofPath,"utf8");
 const digest=createHash("sha256").update(source).digest("hex");
 assert.ok(["6bc5ad409917e33660f0deb81fe5e868e4081f77471f069caf639ef4830efa4e","1458fb0b26c743936f948e65a89aecb5fba0ed46187dc6d657ad1c2b8db6506e"].includes(digest),"quantity proof preimage");
 const before='const quantities=qvalues.map((x:any)=>entities.get(v.reference(x)!));const names=';
 const after='const names=';
 assert.equal(source.split(before).length,2,"quantity SET preimage");
 let proof=source.replace(before,after);
 const anchor=' for(let i=0;i<8;i++){const q=quantities[i];';
 const replacement=` const byName=new Map<string,any>();for(const value of qvalues){const id=v.reference(value),q=id===undefined?undefined:entities.get(id),name=q&&v.text(q.args[0]);if(typeof name!=="string"||!names.includes(name)||byName.has(name))fail();byName.set(name,q)}const quantities=names.map(name=>byName.get(name));
 for(let i=0;i<8;i++){const q=quantities[i];`;
 assert.equal(proof.split(anchor).length,2,"quantity role validation preimage");
 proof=proof.replace(anchor,replacement);updates.set(wallQuantityProofPath,proof);return updates;
}
