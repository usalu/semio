import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../💽️failure/🧬️schema/🔣️.json" with {type:"json"};
import { BoundedDiagnosticsV1, cargoArtifactDiskFullEvidenceV1 } from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts";
import { retryArtifactCompilerFullV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/💽️recovery/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import { productsPublicationFailureV1, productsPathFailureV1, productsWriteFailureV1 } from "../../💽️failure/🟦️.ts";

test("only actual products ENOSPC gains publication context",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  const source=Object.assign(new Error("original write failure"),{code:row.code});
  const facts={volume:row.volume,root:"/products",path:"/products/scratch/model.wasm",availableBytes:row.available};
  expect(new Ajv().validate(schema,facts)).toBe(true);
  const result=productsPublicationFailureV1(source,facts);
  const expected=Boolean((db.query("select ?1 = 'ENOSPC' and ?2 = 'products' as value").get(row.code,row.volume) as {value:number}).value);
  expect(expected).toBe(row.expected);
  if(expected){expect(result).toMatchObject({code:"ENOSPC",volume:"products",root:"/products",availableBytes:row.available,cause:source});expect((result as Error).message).toContain("/products/scratch/model.wasm");}else expect(result).toBe(source);
 }}finally{db.close();}
});

test("products full does not invoke Rust compiler recovery",async()=>{
 const cause=Object.assign(new Error("write"),{code:"ENOSPC"});
 const failure=productsPublicationFailureV1(cause,{volume:"products",root:"/products",path:"/products/model",availableBytes:0});
 let attempts=0,recoveries=0;
 await expect(retryArtifactCompilerFullV1(async()=>{attempts++;throw failure;},{check:()=>{},recover:async()=>{recoveries++;}})).rejects.toBe(failure);
 expect({attempts,recoveries}).toEqual({attempts:1,recoveries:0});
});

test("path attribution excludes Rust, sibling prefixes and missing paths",()=>{
 for(const path of ["/rust/model","/products-other/model",undefined]){
  const cause=Object.assign(new Error("write"),{code:"ENOSPC",path});
  expect(productsPathFailureV1(cause,"/products")).toBe(cause);
 }
 const cause=Object.assign(new Error("write"),{code:"ENOSPC",path:"/products/model"});
 expect(productsPathFailureV1(cause,"/products")).toMatchObject({code:"ENOSPC",root:"/products",path:"/products/model",cause});
});

test("failed free-space observation cannot hide the original write failure",()=>{
 const cause=Object.assign(new Error("write"),{code:"ENOSPC"});
 expect(productsWriteFailureV1(cause,"/missing-product-volume","/missing-product-volume/model")).toMatchObject({code:"ENOSPC",availableBytes:null,cause});
});

test("admission closure quoting Products failure is not compiler evidence",()=>{
 for(const line of ["Original resource admission closed - first failure: ENOSPC: no space left on device, write","[native-build] shutdown: Original process admission closed - first failure: ENOSPC","First failure: ENOSPC: no space left on device, write (the later refusal \"Original resource admission closed\" is only its consequence.)","Erster Fehler: ENOSPC (die spätere Ablehnung \"Original resource admission closed\" ist nur seine Folge.)"]){
  const diagnostics=new BoundedDiagnosticsV1(null,()=>{});diagnostics.line(line);
  expect(cargoArtifactDiskFullEvidenceV1(diagnostics,false,false)).toBeUndefined();
 }
 const direct=new BoundedDiagnosticsV1(null,()=>{});direct.line("error: failed to write: No space left on device (os error 28)");
 expect(cargoArtifactDiskFullEvidenceV1(direct,false,false)).toMatchObject({kind:"cargo-compiler-disk-full"});
});
