import assert from "node:assert/strict";
import Ajv from "ajv";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const module=await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts")));
const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const root=mkdtempSync(join(generated,"lock-diag-"));
try{
 writeFileSync(join(root,"Cargo.toml"),`[workspace]\nmembers=["a"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nmember-manifests=["a/Cargo.toml"]\n`);mkdirSync(join(root,"a"));writeFileSync(join(root,"a/Cargo.toml"),`[package]\nname="a"\nversion="0.1.0"\nedition="2021"\n`);
 const original=process.stderr.write,lines=[];process.stderr.write=function(chunk,...rest){lines.push(String(chunk));return true;};const failure=Error("fixture failure"),control={signal:new AbortController().signal};let caught;
 const invoke=new Function("fn","root","control","failure","return fn(root,[\"build\",\"--manifest-path\",root+\"/a/Cargo.toml\"],root,{},control,{lock:async()=>{throw failure;}});\n//# sourceURL="+root+"/caller.ts");
 try{await invoke(module.refreshCargoLockBeforeAdmissionV1,root,control,failure);}catch(error){caught=error;}finally{process.stderr.write=original;}
 assert.equal(caught,failure);const row=JSON.parse(lines.find(line=>line.startsWith("[cargo-lock-context] ")).slice("[cargo-lock-context] ".length));assert.equal(new Ajv().validate(JSON.parse((await import("node:fs")).readFileSync("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔐️lock-diagnostic/🧬️schema/🔣️.json","utf8")),row),true);assert.equal(row.phase,"refresh");assert.equal(row.compilerStore,"unverified");assert.ok(row.frames.some(frame=>frame.startsWith("caller.ts:"))); assert.ok(!JSON.stringify(row).includes(root));console.log("injected lock failure context passed");
}finally{rmSync(root,{recursive:true,force:true});}
