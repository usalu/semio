import {expect, test} from "bun:test";
import {mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync} from "node:fs";
import {join} from "node:path";
import {writeTextAtomicV1} from "../🟦️.ts";
import verdict from "./verdict.json";

test("a replacement publishes exact text and a failed replacement preserves the previous verdict",()=>{
 const parent=process.env.SEMIO_TEST_ARTIFACT_DIR!;
 mkdirSync(parent,{recursive:true});
 const root=mkdtempSync(join(parent,"atomic-verdict-"));
 try {
  const path=join(root,"result.json");
  writeTextAtomicV1(path,verdict.first);
  expect(readFileSync(path,"utf8")).toBe(verdict.first);
  expect(()=>writeTextAtomicV1(path,verdict.second,()=>{throw Error("cancelled");})).toThrow("cancelled");
  expect(readFileSync(path,"utf8")).toBe(verdict.first);
  writeTextAtomicV1(path,verdict.second);
  expect(readFileSync(path,"utf8")).toBe(verdict.second);
  expect(readdirSync(root)).toEqual(["result.json"]);
 } finally { rmSync(root,{recursive:true,force:true}); }
});
