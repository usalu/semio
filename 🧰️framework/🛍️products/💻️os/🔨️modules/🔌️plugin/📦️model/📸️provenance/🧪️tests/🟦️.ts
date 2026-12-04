import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {assertComponentCheckoutProvenanceV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const digest=(rows:readonly (readonly string[])[])=>new Bun.CryptoHasher("sha256").update(JSON.stringify([...rows].sort((a,b)=>Buffer.compare(Buffer.from(a.join("\0")),Buffer.from(b.join("\0")))))).digest("hex");

test("component provenance agrees with the recorded checkout rows",async()=>{
 const root=fileURLToPath(new URL("./📸️snapshot/",import.meta.url));
 for(const row of fixture.cases){let sources=fixture.rows.map(item=>[...item] as [string,string]);if(row.kind==="missing")sources[0]![0]="absent.rs";if(row.kind==="changed")sources[0]![1]="0".repeat(64);if(row.kind==="duplicate")sources.push([...sources[0]!] as [string,string]);const sourceTreeDigest=row.kind==="digest"?"0".repeat(64):digest(sources);const run=assertComponentCheckoutProvenanceV1(root,{sources,sourceTreeDigest});if(row.accepted)await expect(run).resolves.toBeUndefined();else await expect(run).rejects.toThrow();}
});
