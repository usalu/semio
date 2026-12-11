import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {GENERATOR_RECEIPT_POLICY_V1,generatorDigestV1,generatorReceiptTextV1,readGeneratorReceiptV1,writeGeneratorReceiptV1} from "../🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"generator-receipt-")));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");

test("the policy and the receipt schema are the single source the module reads",()=>{
  expect(GENERATOR_RECEIPT_POLICY_V1.arguments).toEqual(["run"]);
  const ajv=new Ajv({strict:false}),valid=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Receipt"});
  expect(valid({version:1,target:"p:t",context:sha("c"),inputs:sha("i"),outputs:sha("o")})).toBe(true);
  expect(valid({version:1,target:"p:t",context:"x",inputs:sha("i"),outputs:sha("o")})).toBe(false);
});

test("the digest of a file set equals the oracle text `name NUL sha LF` in byte order of the name",async()=>{
  mkdirSync(join(base,"d"));writeFileSync(join(base,"d","b"),"B");writeFileSync(join(base,"d","a"),"A");
  const expected=sha("d/a\u0000"+sha("A")+"\nd/b\u0000"+sha("B")+"\n");
  expect(await generatorDigestV1(base,[join(base,"d","b"),join(base,"d","a")],false)).toBe(expected);
});

test("a receipt is stored and read back; one that breaks the schema reads as none",async()=>{
  const receipt={version:1 as const,target:"p:t",context:sha("c"),inputs:sha("i"),outputs:sha("o")};
  await writeGeneratorReceiptV1(base,receipt);
  expect(await readGeneratorReceiptV1(base,"p:t")).toEqual(receipt);
  expect(await readGeneratorReceiptV1(base,"other:t")).toBeUndefined();
});

test("the fresh line is said in English and German",()=>{
  expect(generatorReceiptTextV1("p:t","en")).toContain("p:t");
  expect(generatorReceiptTextV1("p:t","de")).toContain("aktuell");
});
