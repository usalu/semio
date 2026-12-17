/** 🧾 Contract: the closed release source receipt carries the optional `grantFormat` of its binary (the highest grant format that binary reads): a receipt without it stays valid, a receipt with a whole `grantFormat` of at least 1 is valid, every other value and every other extra key is refused. Ajv, an independent validator, agrees on every receipt.
 * @see ../../../../🔨️build/📦️release/🔣️.json
 * @see ../🟨️.mjs (`verifyNativeReleaseReceiptV1`) */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import release from "../../../🔨️build/📦️release/🔣️.json";
import {verifyNativeReleaseReceiptV1} from "../🟨️.mjs";
import attestation from "../../🧫️fixtures/dispatcher-attestation.json";

const digest=(seed:string)=>seed.repeat(64).slice(0,64),binary={name:process.platform==="win32"?"repo.exe":"repo",sha256:digest("a"),bytes:1024};
const base={version:1,source:digest("1"),lock:digest("2"),configuration:digest("3"),toolchain:digest("4"),toolchainIdentity:digest("5"),recipe:digest("6"),plan:digest("7"),observation:digest("8"),binary};
const text=(value:object)=>JSON.stringify(value)+"\n";
const cases:readonly [string,object,boolean][]=[
 ["a receipt without grantFormat",base,true],
 ["a receipt with grantFormat 9",{...base,grantFormat:9},true],
 ["a receipt with grantFormat 10",{...base,grantFormat:10},true],
 ["grantFormat 0",{...base,grantFormat:0},false],
 ["a fractional grantFormat",{...base,grantFormat:9.5},false],
 ["a grantFormat as text",{...base,grantFormat:"9"},false],
 ["an unknown extra key",{...base,extra:1},false],
 ["an unknown extra key beside grantFormat",{...base,grantFormat:9,extra:1},false]
];

test("the verifier and Ajv accept and refuse the same release receipts",()=>{
 const check=new Ajv({strict:false}).compile(release);
 for(const [name,value,valid] of cases){
  expect(check(value),`${name}: Ajv`).toBe(valid);
  const run=()=>verifyNativeReleaseReceiptV1(text(value),process.platform,binary.sha256,binary.bytes);
  if(valid)expect(run,name).not.toThrow();else expect(run,name).toThrow();
 }
});

test("the release verifier binds a separate dispatcher to the correct platform",()=>{
 const check=new Ajv({strict:false}).compile(release);
 for(const row of attestation.cases){
  const platform=row.platform??"darwin";
  const frontend={name:platform==="win32"?"repo.exe":"repo",sha256:attestation.binaryDigest,bytes:attestation.binaryBytes};
  const value={...base,binary:frontend,...row.dispatcher===null?{}:{dispatcher:row.dispatcher}};
  expect(check(value),row.title).toBe(row.schema);
  const verify=()=>verifyNativeReleaseReceiptV1(text(value),platform,frontend.sha256,frontend.bytes);
  if(row.verified)expect(verify,row.title).not.toThrow();else expect(verify,row.title).toThrow();
 }
});
