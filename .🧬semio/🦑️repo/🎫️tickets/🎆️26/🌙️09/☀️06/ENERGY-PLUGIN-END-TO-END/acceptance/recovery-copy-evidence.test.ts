import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import cases from "./recovery-copy-evidence.json";
import {recoveryCopyEvidence} from "./recovery-copy-evidence.ts";
import {scenario} from "./scenarios/95c-stored-version-copy.ts";
import {decodeDocumentArchiveBytes,encodeDocumentArchiveBytes} from "../../../../../../../../🧰️framework/🔨️modules/🪢️wire-contracts/📦️archive/🟦️.ts";

test("recovery evidence agrees with independent SQLite identity and source checks",()=>{
 const db=new Database(":memory:");
 try{const sql=db.query(`SELECT (?1 = ?2 AND ?3 != ?1 AND ?4 = ?5 AND ?6 = 1 AND ?7 = ?8 AND ?9 = ?10 AND ?11 = ?12 AND length(?1) > 0 AND length(?3) > 0 AND ?13 < ?14) AS accepted`);
  for(const row of cases){const b=row.before,a=row.after,c=row.copy;const independent=sql.get(b.id,a.id,c.id,JSON.stringify(b),JSON.stringify(a),c.head.revision,c.head.bytes,b.previous!.bytes,c.head.hash,b.previous!.hash,JSON.stringify(c.references),JSON.stringify(b.references),b.previous!.revision,b.head.revision) as {accepted:number};expect(Boolean(independent.accepted)).toBe(row.accepted);expect(recoveryCopyEvidence(b,a,c)).toBe(row.accepted);}
 }finally{db.close()}
});

test("the controlled head fault deterministically fails the actual archive decoder",async()=>{
 const original=encodeDocumentArchiveBytes({parent_pack:Uint8Array.of(1,2),parent_spr:Uint8Array.of(3),members:[]});
 expect(decodeDocumentArchiveBytes(original).parent_pack).toEqual(Uint8Array.of(1,2));
 const damaged=original.slice();damaged[0]=0;
 expect(original[0]).toBe(1);expect(()=>decodeDocumentArchiveBytes(damaged)).toThrow("unsupported or missing version");
 const hash=async(bytes:Uint8Array)=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)));
 expect(await hash(damaged)).not.toEqual(await hash(original));
});

test("the candidate scenario has its own discoverable identity",()=>{expect(scenario.id).toBe("stored-version-copy");expect(typeof scenario.run).toBe("function")});

test("the published evidence list names every and only scenario check",async()=>{
 const list=await Bun.file(new URL("../site/stored-version-copy-evidence.json",import.meta.url)).json();
 const source=await Bun.file(new URL("./scenarios/95c-stored-version-copy.ts",import.meta.url)).text();
 const checks=[...source.matchAll(/check\(\x22([^\x22]+)\x22/gu)].map(match=>match[1]);
 expect(list.scenario).toBe(scenario.id);expect(list.checks).toEqual(checks);expect(new Set(checks).size).toBe(checks.length);expect(checks.length).toBe(21);
});
