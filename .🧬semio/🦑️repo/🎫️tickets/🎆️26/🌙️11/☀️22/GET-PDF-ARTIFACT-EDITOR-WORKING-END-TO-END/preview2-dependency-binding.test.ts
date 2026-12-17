import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {mkdirSync,writeFileSync,symlinkSync,rmSync,mkdtempSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
const {preview2DependencyIdentityV1,requirePreview2DependencyIdentityV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts"));

test("preview2 dependency identity matches lock rows and installed version",()=>{
 const valid={name:"@bytecodealliance/preview2-shim",version:"0.30.0"},row=["@bytecodealliance/preview2-shim@0.30.0","",{},"sha512-one"];
 const schema={type:"array",minItems:4,maxItems:4},ajv=new Ajv(),db=new Database(":memory:");
 try{
  expect(ajv.validate(schema,row)).toBe(true);
  expect((db.query("select json_extract(?, '$[0]') = ? as ok").get(JSON.stringify(row),valid.name+"@"+valid.version) as {ok:number}).ok).toBe(1);
  expect(preview2DependencyIdentityV1(row,row,valid)).toBe(true);
  expect(preview2DependencyIdentityV1(row,[row[0],"",{},"sha512-other"],valid)).toBe(false);
  expect(preview2DependencyIdentityV1(row,row,{...valid,version:"0.31.0"})).toBe(false);
 }finally{db.close();}
});

test("the overlay resolves its bound generation against the captured lock",()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"preview2-")),cut=join(root,"cut"),overlay=join(root,"overlay"),generation=join(root,"generation"),key="@bytecodealliance/preview2-shim";
 const row=[key+"@0.30.0","",{},"sha512-one"],lock=JSON.stringify({packages:{[key]:row}}),pkg=join(generation,"node_modules",key),bound=join(overlay,"node_modules","@bytecodealliance");
 try{
  mkdirSync(cut,{recursive:true});mkdirSync(pkg,{recursive:true});mkdirSync(bound,{recursive:true});
  writeFileSync(join(cut,"bun.lock"),lock);writeFileSync(join(generation,"bun.lock"),lock);writeFileSync(join(pkg,"package.json"),JSON.stringify({name:key,version:"0.30.0"}));
  symlinkSync(pkg,join(bound,"preview2-shim"),"dir");
  expect(()=>requirePreview2DependencyIdentityV1(cut,overlay)).not.toThrow();
  writeFileSync(join(generation,"bun.lock"),JSON.stringify({packages:{[key]:[row[0],"",{},"sha512-other"]}}));
  expect(()=>requirePreview2DependencyIdentityV1(cut,overlay)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
