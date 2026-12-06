import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {assertComponentCheckoutProvenanceV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const digest=(rows:readonly (readonly (string | null)[])[])=>new Bun.CryptoHasher("sha256").update(JSON.stringify([...rows].sort((a,b)=>Buffer.compare(Buffer.from(a.join("\0")),Buffer.from(b.join("\0")))))).digest("hex");

test("component provenance agrees with the recorded checkout rows",async()=>{
 const root=fileURLToPath(new URL("./📸️snapshot/",import.meta.url));
 for(const row of fixture.cases){let sources=fixture.rows.map(item=>[...item] as [string,string]);if(row.kind==="missing")sources[0]![0]="absent.rs";if(row.kind==="changed")sources[0]![1]="0".repeat(64);if(row.kind==="duplicate")sources.push([...sources[0]!] as [string,string]);const sourceTreeDigest=row.kind==="digest"?"0".repeat(64):digest(sources);const run=assertComponentCheckoutProvenanceV1(root,{sources,sourceTreeDigest});if(row.accepted)await expect(run).resolves.toBeUndefined();else await expect(run).rejects.toThrow();}
});

test("checkout provenance proves absent probes in live and snapshot scopes",async()=>{
 const snapshot=fileURLToPath(new URL("./📸️snapshot/",import.meta.url));
 const sources=[...fixture.rows.map(row=>[...row] as [string,string | null]),["absent-probe",null] as [string,string | null]];
 await expect(assertComponentCheckoutProvenanceV1(snapshot,{sources,sourceTreeDigest:digest(sources)})).resolves.toBeUndefined();
 const falseAbsence=[[fixture.rows[0]![0]!,null] as [string,string | null]];
 await expect(assertComponentCheckoutProvenanceV1(snapshot,{sources:falseAbsence,sourceTreeDigest:digest(falseAbsence)})).rejects.toThrow();
 const live=mkdtempSync(join(tmpdir(),"component-checkout-"));
 try {
  const rows:[[string,string | null],[string,string | null]]=[["source",new Bun.CryptoHasher("sha256").update("source").digest("hex")],["probe",null]];
  writeFileSync(join(live,"source"),"source");
  await expect(assertComponentCheckoutProvenanceV1(live,{sources:rows,sourceTreeDigest:digest(rows)},undefined,"live")).resolves.toBeUndefined();
  mkdirSync(join(live,"probe"));
  await expect(assertComponentCheckoutProvenanceV1(live,{sources:rows,sourceTreeDigest:digest(rows)},undefined,"live")).rejects.toThrow();
 } finally { rmSync(live,{recursive:true,force:true}); }
});
