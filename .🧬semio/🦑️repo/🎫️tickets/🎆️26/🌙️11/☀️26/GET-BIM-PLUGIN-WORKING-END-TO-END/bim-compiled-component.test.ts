import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import { assertGuardedBimComponentReceiptV1 } from "./bim-compiled-component.ts";
import vectors from "./bim-compiled-component.vectors.json";

const component = {
  schema:"semio.plugin.component-receipt/v1", pluginId:"bim", packageId:"semio:bim", profile:"release",
  target:"wasm32-wasip2", wasmSha256:"a".repeat(64), wasmBytes:8, semanticDescriptorSha256:"b".repeat(64),
  toolchain:"rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",
  sourceTreeDigest:"c".repeat(64), provenanceSha256:"d".repeat(64),
};
const hash = (text:string) => createHash("sha256").update(text).digest("hex");
const issued = JSON.stringify(component,null,2)+"\n";
for(const row of vectors) test(row.label,()=>{
  const observed = {...component,...row.changes};
  const bytes = JSON.stringify(observed,null,row.compact?undefined:2)+"\n";
  const expected = {componentSha256:row.compilerSha256??component.wasmSha256,
    componentReceiptSha256:hash(row.repin?bytes:issued)};
  using db = new Database(":memory:");
  const oracle = db.query(`SELECT ?1='bim' AND ?2='semio:bim' AND ?3='release'
    AND ?4=?5 AND ?6=?7 AND ?8 AS valid`)
    .get(observed.pluginId,observed.packageId,observed.profile,observed.wasmSha256,expected.componentSha256,
      hash(bytes),expected.componentReceiptSha256,Number(!row.compact)) as {valid:number};
  expect(Boolean(oracle.valid)).toBe(row.valid);
  const verify = () => assertGuardedBimComponentReceiptV1(bytes,expected);
  if(row.valid)expect(verify()).toEqual(component);
  else expect(verify).toThrow();
});
