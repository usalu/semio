import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdtempSync,rmSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {acquireResourceLease,existingResourceLeasesPublishedV1} from "../../🟦️.ts";

/** 🔭️ Contract: the publication probe never creates a database and says true only when the directory admission and every named resource have one, so an existing-only reader is entered only when it can succeed. */
const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir()),"published-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));
const file=(resource:string)=>join(root,createHash("sha256").update(resource).digest("hex")+".sqlite");

test("a directory without any database or without a directory publishes nothing and stays untouched",()=>{
 expect(existingResourceLeasesPublishedV1(root,["native-fixed-image:/a"])).toBe(false);
 expect(existingResourceLeasesPublishedV1(join(root,"missing"),[])).toBe(false);
 expect(existsSync(file("native-fixed-image:/a"))).toBe(false);
 expect(existsSync(join(root,"missing"))).toBe(false);
});

test("a resource is published once it was claimed and an unclaimed resource still is not",async()=>{
 const signal=new AbortController().signal,lease=await acquireResourceLease({directory:root,resource:"native-fixed-image:/a",mode:"shared",signal,control:null} as never);
 try{
  expect(existsSync(file("native-fixed-image:/a"))).toBe(true);
  expect(existingResourceLeasesPublishedV1(root,["native-fixed-image:/a"])).toBe(true);
  expect(existingResourceLeasesPublishedV1(root,["native-fixed-image:/a","native-storage-mapping:b"])).toBe(false);
  expect(existsSync(file("native-storage-mapping:b"))).toBe(false);
 }finally{lease.release();}
});
