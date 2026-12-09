import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,mkdirSync,rmSync,writeFileSync,readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {GREEN_CONTRACTS_V1,greenContractDigestV1,greenContractsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

/** 📜️ Contract: two contract texts have the same digest exactly when they have the same behaviour (descriptions, titles and messages are free), equal to an independent Python implementation on the vectors; a binary only vouches for the contract files it embeds verbatim.
 * @see ../🟦️.ts */
const kinds=(row:{kind:string})=>row.kind as "facts"|"ledger"|"capacity-policy";

test("the digest verdicts equal the Python oracle and the authored expectation on every vector",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),"verdict",JSON.stringify(fixture.cases)],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const oracle=JSON.parse(run.stdout) as boolean[];
 fixture.cases.forEach((row,index)=>{
  const ours=greenContractDigestV1(kinds(row),row.left)===greenContractDigestV1(kinds(row),row.right);
  expect([row.name,ours]).toEqual([row.name,row.equal]);expect([row.name,oracle[index]]).toEqual([row.name,row.equal]);
 });
});

test("a text that is no contract of its kind has no digest",()=>{
 expect(greenContractDigestV1("facts","{not json")).toBeUndefined();
 expect(greenContractDigestV1("ledger","{}")).toBeUndefined();
 expect(greenContractDigestV1("capacity-policy","{}")).toBeUndefined();
});

test("the declared contract files of this checkout all read, and a binary vouches only for the ones it embeds",()=>{
 const root=join(import.meta.dir,"../../../../../../../../../../.."),live=greenContractsV1(root);
 expect(Object.keys(live!)).toEqual(GREEN_CONTRACTS_V1.map(row=>row.path));
 const copy=mkdtempSync(join(tmpdir(),"green-contracts-"));
 try{
  for(const row of GREEN_CONTRACTS_V1){const target=join(copy,...row.path.split("/"));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,readFileSync(join(root,...row.path.split("/"))));}
  const embedded=Buffer.concat([Buffer.from("MZ"),...GREEN_CONTRACTS_V1.map(row=>readFileSync(join(copy,...row.path.split("/"))))]);
  expect(greenContractsV1(copy,embedded)).toEqual(live);
  expect(greenContractsV1(copy,embedded.subarray(0,embedded.length-50))).toBeUndefined();
  expect(greenContractsV1(join(copy,"missing"))).toBeUndefined();
 }finally{rmSync(copy,{recursive:true,force:true});}
});
