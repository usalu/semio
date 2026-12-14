import {test} from "node:test";
import assert from "node:assert/strict";
import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,readdirSync,rmSync,symlinkSync} from "node:fs";
import {join,resolve} from "node:path";
import {createHash} from "node:crypto";
import {pathToFileURL} from "node:url";
import {beginExternReceiptV1,finishExternReceiptV1} from "./🗑️generated/vc/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔗️extern-receipt/🟦️.ts";
test("extern capture keeps duplicates and rejects mutation and missing outputs",async()=>{
 const base=mkdtempSync(resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/vc/case-"));
 try{
  const cwd=base,root=join(base,"r"),out=join(base,"o"),file=join(base,"lib.rlib"),output=join(out,"libx.rlib");
  mkdirSync(root);mkdirSync(out);writeFileSync(file,"alpha");writeFileSync(output,"output");writeFileSync(join(base,"x.rs"),"source");
  const unit={crateName:"x",source:"x.rs",outDir:out,target:"wasm32-wasip2",externs:[{name:"a",flags:"",path:file},{name:"alias",flags:"priv:",path:file},{name:"a",flags:"",path:file}]};
  const {parseRustcUnitV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts")));
  const {expectedOutputsV1}=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/✅️complete/🟦️.ts")));
  const parse=parseRustcUnitV1,expected=expectedOutputsV1,args=["--crate-name","x","--crate-type=lib","--out-dir",out,"--emit=link","--extern","a="+file,"--extern","priv:alias="+file,"--extern","a="+file,"x.rs"];
  assert.deepEqual(parseRustcUnitV1(args).externs,unit.externs);
  const pending=beginExternReceiptV1(root,cwd,args,parse,expected);assert.ok(pending);
  finishExternReceiptV1(pending,[output]); const files=readdirSync(root);assert.equal(files.length,1);
  const receipt=JSON.parse(readFileSync(join(root,files[0]),"utf8"));
  assert.deepEqual(receipt.externs.map(x=>x.name),["a","alias","a"]);assert.equal(receipt.externs[0].sha256,createHash("sha256").update("alpha").digest("hex"));
  assert.equal(receipt.outputs[0].sha256,createHash("sha256").update("output").digest("hex"));
  finishExternReceiptV1(pending,[output]);assert.equal(readdirSync(root).length,1);
  const changed=beginExternReceiptV1(root,cwd,args,parse,expected);writeFileSync(file,"changed");finishExternReceiptV1(changed,[output]);assert.equal(readdirSync(root).length,1);
  const missing=beginExternReceiptV1(root,cwd,args,parse,expected);finishExternReceiptV1(missing,[]);assert.equal(readdirSync(root).length,1);
  const other=join(base,"other");mkdirSync(other);const foreign=join(other,"libx.rlib");writeFileSync(foreign,"output");
  const wrong=beginExternReceiptV1(root,cwd,args,parse,expected);finishExternReceiptV1(wrong,[foreign]);assert.equal(readdirSync(root).length,1);
  assert.equal(beginExternReceiptV1(root,cwd,[...args,"--out-dir",other],parse,expected),undefined);
  assert.equal(beginExternReceiptV1(root,cwd,["@a",...args],parse,expected),undefined);
  const link=join(base,"alias");symlinkSync(file,link);assert.equal(beginExternReceiptV1(root,cwd,args.map(a=>a.replace(file,link)),parse,expected),undefined);
 } finally {rmSync(base,{recursive:true,force:true});}
});
