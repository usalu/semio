import {expect,test} from "bun:test";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {isAbsolute,join} from "node:path";
import {packStaticSite} from "../🟦️.ts";

test("each changed packed release owns a stable update worker",async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!artifacts||!isAbsolute(artifacts))throw Error("Issued test artifacts required");
 const root=mkdtempSync(join(artifacts,"site-update-")),source=join(root,"source"),first=join(root,"first"),second=join(root,"second");
 try{
  mkdirSync(join(source,"assets"),{recursive:true});writeFileSync(join(source,"index.html"),'<html><body><script type="module" src="/assets/app.js"></script></body></html>');
  writeFileSync(join(source,"assets","app.js"),"globalThis.release=1;");await packStaticSite({source,out:first,versioned:{stableRoots:[]}});
  const worker=readFileSync(join(first,"semio-update-worker.js"),"utf8");expect(worker).toContain("semio.plugin-modules");
  writeFileSync(join(source,"assets","app.js"),"globalThis.release=2;");await packStaticSite({source,out:second,versioned:{stableRoots:[]}});
  expect(readFileSync(join(second,"semio-update-worker.js"),"utf8")).not.toBe(worker);
 }finally{rmSync(root,{recursive:true,force:true});}
},30000);
