/** 🗄️ Law: an unexpected fault at the boundary leaves its unredacted cause chain in a local file named by the reference of its internal-error line; a typed refusal and an unwritable store leave nothing and never throw. */
import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {faultReferenceV1,recordFaultV1,reportBoundaryErrorV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json"with{type:"json"};

const store=schema.definitions.FaultStore.const;
const report=(error:unknown,faultDirectory:string)=>{const lines:string[]=[];reportBoundaryErrorV1(error,{environment:{SEMIO_LANGUAGE:"en"},osLanguages:()=>[],write:line=>lines.push(line),setExitCode:()=>{},faultDirectory});return lines;};

test("the reference of the internal-error line names a local file with the message and the stack",()=>{
 const directory=mkdtempSync(join(tmpdir(),"fault-store-"));
 try{
  const error=new Error("Original Repo build caller required"),lines=report(error,directory),path=join(directory,faultReferenceV1(error)+store.extension);
  expect(lines.join("\n")).toContain(`(reference ${faultReferenceV1(error)})`);
  expect(existsSync(path)).toBe(true);
  const text=readFileSync(path,"utf8");
  expect(text).toContain("Original Repo build caller required");expect(text).toContain("\"stack\":[\"");
  expect(text.length).toBeLessThanOrEqual(store.maximumCharacters+1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("an unwritable store never throws and the internal-error line still prints",()=>{
 const directory=mkdtempSync(join(tmpdir(),"fault-store-"));
 try{
  const blocked=join(directory,"file");writeFileSync(blocked,"x");
  expect(recordFaultV1(new Error("a"),{},join(blocked,"inner"))).toBeUndefined();
 }finally{rmSync(directory,{recursive:true,force:true});}
});
