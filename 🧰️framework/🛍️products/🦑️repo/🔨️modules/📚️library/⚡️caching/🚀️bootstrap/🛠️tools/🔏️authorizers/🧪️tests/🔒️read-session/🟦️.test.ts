import {expect, test} from "bun:test";
import {resolve} from "node:path";
import {captureNxAuthorizerSourcesV1,readNxAuthorizerSourceV1} from "../../🟦️.ts";
import {createNxAuthorizerReadSessionV1,withNxAuthorizerReadSessionV1} from "../../🔒️read-session/🟦️.ts";

test("shared read failures retain each capture's lineage and original cause",async()=>{
 const root=process.cwd(),session=createNxAuthorizerReadSessionV1(),signal=new AbortController().signal;
 const original=Object.assign(new Error("source denied"),{code:"EACCES",path:resolve(root,"denied")}),rejected=Promise.reject(original);
 rejected.catch(()=>undefined);
 for(const entry of ["package.json","Cargo.toml"])session.files.set(resolve(root,entry),rejected);
 const failures: any[]=[];
 await withNxAuthorizerReadSessionV1(session,async()=>{for(const entry of ["package.json","Cargo.toml"])try{await captureNxAuthorizerSourcesV1(root,entry,signal);}catch(error){failures.push(error);}});
 expect(failures).toHaveLength(2);
 for(const [index,entry] of ["package.json","Cargo.toml"].entries()){
  expect(failures[index].cause).toBe(original);
  expect(failures[index].code).toBe("EACCES");
  expect(failures[index].path).toBe(original.path);
  expect(failures[index].message).toBe(original.message);
  expect(failures[index].lineage).toMatchObject({entry,request:entry,code:"EACCES",failedPath:original.path});
 }
 expect(failures[0].lineage).not.toBe(failures[1].lineage);
 expect((original as any).lineage).toBeUndefined();
});

test("successful shared reads borrow the same bytes",async()=>{
 const root=process.cwd(),session=createNxAuthorizerReadSessionV1(),signal=new AbortController().signal,bytes=new Uint8Array([1,2,3]);
 session.files.set(resolve(root,"package.json"),Promise.resolve(bytes));
 await withNxAuthorizerReadSessionV1(session,async()=>{
  expect(await readNxAuthorizerSourceV1(root,"package.json",signal)).toBe(bytes);
  expect(await readNxAuthorizerSourceV1(root,"package.json",signal)).toBe(bytes);
 });
});
