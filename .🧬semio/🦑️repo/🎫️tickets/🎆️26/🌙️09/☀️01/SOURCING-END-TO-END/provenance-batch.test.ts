import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import fixture from "./provenance-batch.json" with { type: "json" };
import { assertComponentCheckoutProvenanceV1, assertComponentCheckoutProvenancesV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️provenance/🟦️.ts";
const sha = (value: string) => createHash("sha256").update(value).digest("hex");
test("batch checks each model with one fresh ledger and physical absence", async () => {
 const base = join(import.meta.dir, "🗑️generated"); await mkdir(base, {recursive:true}); const root = await mkdtemp(join(base,"provenance-"));
 try {
  const [a,b] = fixture.files; const rows = [[a!.path,sha(a!.text)],[b!.path,sha(b!.text)],[fixture.absent,null]] as const;
  for (const file of fixture.files) await writeFile(join(root,file.path),file.text);
  const ledger = () => rows.slice(0,2).map(([name,digest])=>["f",name,digest,"-"].join("\t")).join("\n")+"\n";
  await writeFile(join(root,".snapshot.rows"),ledger());
  const evidence = rows.map(row=>({sources:[row],sourceTreeDigest:sha(JSON.stringify([row]))}));
  for(const row of evidence) await assertComponentCheckoutProvenanceV1(root,row);
  await assertComponentCheckoutProvenancesV1(root,evidence);
  await writeFile(join(root,fixture.absent),"appeared"); await expect(assertComponentCheckoutProvenancesV1(root,evidence)).rejects.toThrow();
  await rm(join(root,fixture.absent)); await writeFile(join(root,".snapshot.rows"),ledger().replace(sha(b!.text),"0".repeat(64))); await expect(assertComponentCheckoutProvenancesV1(root,evidence)).rejects.toThrow();
  const duplicate = {sources:[rows[0],rows[0]],sourceTreeDigest:sha(JSON.stringify([rows[0],rows[0]]))}; await expect(assertComponentCheckoutProvenancesV1(root,[duplicate])).rejects.toThrow();
 } finally { await rm(root,{recursive:true,force:true}); }
});
