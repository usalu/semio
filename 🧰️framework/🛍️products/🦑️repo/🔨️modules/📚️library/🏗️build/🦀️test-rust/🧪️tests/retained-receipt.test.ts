import {expect,test} from "bun:test";
import Ajv from "ajv";
import {generateKeyPairSync,sign} from "node:crypto";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import type {FleetRegistryV1} from "../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {retainedRustReceiptTextV1,verifyRetainedRustWorkerReceiptV1,RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1,type RetainedRustExecutionInvocationV1,type RetainedRustHarnessOutcomeV1} from "../📸️retained/🧾️receipt/🟦️.ts";
import fixture from "./retained-receipt.json" with {type:"json"};

test("retained Rust execution receipts bind exact authentic identities and one observed test",async()=>{
 const oracle=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"retained-receipt.py")],{encoding:"utf8",input:JSON.stringify(fixture)});
 expect(oracle.status,oracle.stderr).toBe(0);
 const answers=JSON.parse(oracle.stdout) as readonly Readonly<{invocation:unknown;harness:unknown;text:string;accept:boolean;shape:boolean}>[];
 const valid=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/RetainedExecutionReceipt"});
 const expected=fixture.invocation as RetainedRustExecutionInvocationV1,keys=generateKeyPairSync("ed25519"),unregistered=generateKeyPairSync("ed25519");
 const registry:FleetRegistryV1={
  refresh:async()=>{},learn:async()=>{},key:(worker,role)=>worker===expected.worker&&role==="worker"?keys.publicKey:undefined,
  groupOf:()=>undefined,status:()=>({status:"ok"}),origins:()=>({}),keys:()=>({status:"ok"}),
 };
 for(const [index,row] of fixture.cases.entries()){
  const oracle=answers[index]!;
  const label=row.signing==="other"?"different-receipt-domain":RETAINED_RUST_EXECUTION_SIGNATURE_LABEL_V1;
  const signature=sign(null,Buffer.from(["semio-fleet-v1-document",label,oracle.text].join("\n")),(row.signing==="other-key"?unregistered:keys).privateKey).toString("base64url");
  const receipt={version:1,invocation:oracle.invocation,harness:{...oracle.harness as RetainedRustHarnessOutcomeV1,...row.tamper},signature};
  expect(valid(receipt),row.id).toBe(oracle.shape);
  expect(oracle.accept,row.id).toBe(row.accepted);
  if(row.accepted){
   expect(retainedRustReceiptTextV1(receipt.invocation as RetainedRustExecutionInvocationV1,receipt.harness),row.id).toBe(oracle.text);
   expect(await verifyRetainedRustWorkerReceiptV1(receipt,expected,registry),row.id).toEqual(receipt.harness);
  }else await expect(verifyRetainedRustWorkerReceiptV1(receipt,expected,registry),row.id).rejects.toThrow();
 }
});
