import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import * as contracts from "../📜️contracts/🟦️.ts";

test("contract documents bind each digest to the actual bytes read",()=>{
 const root=fileURLToPath(import.meta.url).split("/🧰️framework/")[0]!,documents=contracts.greenContractDocumentsV1(root);
 expect(documents).toHaveLength(contracts.GREEN_CONTRACTS_V1.length);
 for(const [index,document] of documents!.entries()){
  const declared=contracts.GREEN_CONTRACTS_V1[index]!;
  expect(document.path).toBe(declared.path);
  expect(document.bytes).toEqual(readFileSync(join(root,...declared.path.split("/"))));
  expect(document.digest).toBe(contracts.greenContractDigestV1(declared.kind,document.bytes.toString("utf8")));
 }
 expect(Object.fromEntries(documents!.map(row=>[row.path,row.digest]))).toEqual(contracts.greenContractsV1(root));
 expect(contracts.greenContractDocumentsV1(join(root,"missing-green-contracts"))).toBeUndefined();
});
