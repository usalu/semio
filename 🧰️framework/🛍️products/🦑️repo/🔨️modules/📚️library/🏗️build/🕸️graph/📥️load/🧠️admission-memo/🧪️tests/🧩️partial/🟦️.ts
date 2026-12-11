/** 🧩️ Contract: a read that did not finish still leaves the facts of the owners it observed; the partial memo seeds a read, never answers one.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {ownersOfAdmissionMemoV1,packPartialAdmissionMemoV1,partialAdmissionMemoTextV1,readAdmissionMemoV1,writeAdmissionMemoV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("a partial memo is read back with every observed owner and is marked partial",async()=>{
 const root=mkdtempSync(join(tmpdir(),"partial-memo-"));
 try{
  const path=join(root,fixture.scope+".admission.json"),memo=packPartialAdmissionMemoV1({format:fixture.format,scope:fixture.scope,owners:fixture.owners});
  expect(await writeAdmissionMemoV1(path,memo,1<<20)).toBe(true);
  const oracle=JSON.parse(readFileSync(path,"utf8"));
  expect(oracle.partial).toBe(true);expect(oracle.admission.owners).toEqual([]);expect(oracle.owners.map((owner:{suffix:string})=>owner.suffix)).toEqual(fixture.owners.map(owner=>owner.suffix));
  const lent=await readAdmissionMemoV1(path,fixture.scope,value=>value.format===fixture.format);
  expect(lent?.partial).toBe(true);expect(lent!.observations.length).toBe(2);
  const seen:string[]=[];for await(const owner of ownersOfAdmissionMemoV1(lent!))seen.push(owner.suffix);
  expect(seen).toEqual(fixture.owners.map(owner=>owner.suffix));
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the reason is typed in English and German",()=>{
 const text=partialAdmissionMemoTextV1(fixture.text.owners);
 expect(text.en).toContain("2 projects");expect(text.de).toContain("2 Projekten");
});
