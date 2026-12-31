import { expect,test } from "bun:test";
import { Database } from "bun:sqlite";
import { randomUUID } from "node:crypto";
import { join,resolve } from "node:path";
import { lstat,mkdir,mkdtemp,readFile,rm,writeFile } from "node:fs/promises";
import { observeStoreContentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧾️store-receipt/🟨️.mjs";
import { bindBimRawExportV1, verifyBimRawStoreV1 } from "./bim-candidate-package.ts";
import vectors from "./bim-raw-binding.vectors.json";
import { openCandidate, writeCandidate } from "./site/compact-candidate.mjs";

for(const row of vectors) test("raw export binding "+row.name,()=>{
  const workspace="/held",source=row.source??"/held/compiler",output=row.output??"/held/export";
  const product=row.product??"bim",owner=row.owner??"os-dev:bim:react";
  const sourceProof=row.receiptSource??source,outputProof=row.receiptOutput??output;
  const sha256="d".repeat(64),files=[{path:"index.html",size:9,sha256}];
  const db=new Database(":memory:");
  try {
    const oracle=db.query(`SELECT
      ?1='bim' AND ?2='os-dev:bim:react' AND ?3=?4 AND ?5=?6
      AND instr(?3,?7||'/')=1 AND instr(?5,?7||'/')=1
      AND ?3<>?5 AND instr(?3,?5||'/')<>1 AND instr(?5,?3||'/')<>1 AS valid`)
      .get(product,owner,source,sourceProof,output,outputProof,workspace) as {valid:number};
    expect(Boolean(oracle.valid)).toBe(row.valid);
    const bind=()=>bindBimRawExportV1({schema:"semio.browser-raw-export.v1",product,owner,
      source:resolve(sourceProof),output:resolve(outputProof),files},
      {workspace:resolve(workspace),source:resolve(source),output:resolve(output)});
    if(row.valid)expect(bind()).toEqual([{path:"index.html",bytes:9,sha256}]);
    else expect(bind).toThrow();
  } finally {db.close();}
});

test("raw package verification requires the recorded product digest, even for same-size changes", async () => {
  const workspace = await mkdtemp(join(import.meta.dirname, "🗑️generated", "raw-store-"));
  const path = join(workspace, ".cache", "browser-product");
  try {
    await mkdir(path, { recursive: true });
    const output = join(path, "index.html");
    await writeFile(output, "hello");
    const entry = await observeStoreContentV1(workspace, path);
    const record = { version: 1, project: "@semio-tech/framework-os-dev", target: "build-bim-react-release", entries: [entry], links: [] };
    const db = new Database(":memory:");
    try {
      const expected = db.query("SELECT ?1 || char(10) || length(?2) || char(10) || ?3 || char(10) AS row")
        .get("index.html", "hello", Bun.SHA256.hash("hello", "hex")) as { row: string };
      expect(entry.sha256).toBe(Bun.SHA256.hash(expected.row, "hex"));
    } finally { db.close(); }
    const signal = new AbortController().signal;
    await expect(verifyBimRawStoreV1(workspace, path, record, signal)).resolves.toBeUndefined();
    await expect(verifyBimRawStoreV1(workspace, path, { ...record, project: "different-product" }, signal)).rejects.toThrow("BIM release target");
    await expect(verifyBimRawStoreV1(workspace, path, { ...record, entries: [{ ...entry, path: "unrelated" }] }, signal)).rejects.toThrow("recorded browser product");
    await writeFile(output, "world");
    await expect(verifyBimRawStoreV1(workspace, path, record, signal)).rejects.toThrow("browser product changed");
    await writeFile(output, "hello");
    await writeFile(join(path, "foreign.js"), "extra");
    await expect(verifyBimRawStoreV1(workspace, path, record, signal)).rejects.toThrow("browser product changed");
    await expect(verifyBimRawStoreV1(workspace, path, record, AbortSignal.abort(new Error("cancelled")))).rejects.toThrow("cancelled");
  } finally { await rm(workspace, { recursive: true, force: true }); }
});

test("completed Pages packaging keeps the raw receipt and reclaims the duplicate raw bundle", async () => {
  const generated=join(import.meta.dirname,"🗑️generated");
  const workspace=await mkdtemp(join(generated,"rs-")), candidate=join(generated,"rc-"+randomUUID().slice(0,8));
  const file = (name:string) => join(workspace,name);
  try {
    const { finalizeBimRawScratchV1 } = await import("./bim-candidate-package.ts");
    for (const [mode, complete] of [["accepted",true],["failed",false]] as const) {
      const scratch=file(mode), raw=join(scratch,"raw"), receipt=join(scratch,"raw.json");
      await mkdir(raw,{recursive:true});
      await writeFile(join(raw,"index.html"),"raw page");
      await writeFile(receipt,"native receipt");
      if(complete)await writeCandidate(candidate,[{path:"index.html",source:join(raw,"index.html")}]);
      await finalizeBimRawScratchV1(scratch,await lstat(scratch,{bigint:true}),complete);
      await expect(lstat(raw)).rejects.toMatchObject({code:"ENOENT"});
      if(complete){
        expect(await readFile(receipt,"utf8")).toBe("native receipt");
        const compact=await openCandidate(candidate);
        expect((await compact.readFile("index.html")).toString()).toBe("raw page");
      }else await expect(lstat(receipt)).rejects.toMatchObject({code:"ENOENT"});
    }
    const scratch=file("moved"), other=file("owned");
    await mkdir(scratch);await mkdir(other);
    await expect(finalizeBimRawScratchV1(scratch,await lstat(other,{bigint:true}),false)).rejects.toThrow("Raw export scratch changed");
    expect((await lstat(scratch)).isDirectory()).toBe(true);
  } finally {
    await Promise.all([workspace,candidate].map(path=>rm(path,{recursive:true,force:true})));
  }
});
