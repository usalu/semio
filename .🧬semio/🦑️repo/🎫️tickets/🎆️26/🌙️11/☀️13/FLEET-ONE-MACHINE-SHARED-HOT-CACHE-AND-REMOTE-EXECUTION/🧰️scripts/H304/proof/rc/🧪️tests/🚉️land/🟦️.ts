import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {landRunGatesV1} from "../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts";
import {runBrokenCliV1} from "../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/💥️broken/⌨️command/🟦️.ts";

const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{mkdirSync(artifacts,{recursive:true});const directory=mkdtempSync(join(artifacts,"semio-rust-land-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const crate=(root:string)=>{write(root,"✏️s/base/Cargo.toml",'[package]\nname="base"\nversion="0.1.0"\nedition="2021"\n');write(root,"✏️s/base/src/lib.rs","pub fn one()->u32{1}\n");write(root,"✏️s/user/Cargo.toml",'[package]\nname="user"\nversion="0.1.0"\nedition="2021"\n[dependencies]\nbase={path="../base"}\n');write(root,"✏️s/user/src/lib.rs","pub fn two()->u32{base::one()}\n");};

test("the land gate hands the Rust gate the roots, the changeset, the language and the touched crates, and an unverified answer never counts as passed",scratch(async directory=>{
 const root=join(directory,"live"),overlay=join(directory,"overlay");crate(root);crate(overlay);
 const text="pub fn uno()->u32{1}\n";write(overlay,"✏️s/base/src/lib.rs",text);
 const changeset={stage:{version:1 as const,id:"s",lane:"H177",title:"t",bases:{},deletes:[]},entries:[{path:"✏️s/base/src/lib.rs",op:"write" as const,base:null,after:"0".repeat(64),area:"other"}],bytes:new Map([["✏️s/base/src/lib.rs",new TextEncoder().encode(text)]])};
 const seen:{root:string;overlay:string;language:string;crates:readonly string[];notices:number}[]=[],notices:string[]=[];
 const rows=await landRunGatesV1({root,overlay,cacheDirectory:join(directory,"cache"),changeset,language:"de",bench:false},{rust:async request=>{request.notice("hello");seen.push({root:request.root,overlay:request.overlay,language:request.language,crates:request.crates,notices:request.changeset.entries.length});return {passed:false,lines:["unverified"],unverified:true};},notice:line=>notices.push(line)});
 expect(seen).toEqual([{root,overlay,language:"de",crates:["base"],notices:1}]);
 const row=rows.find(item=>item.id==="rust")!;
 expect(row.status).not.toBe("passed");expect(row.detail).toEqual(["unverified"]);expect(notices).toContain("hello");
}));

test("repo fleet broken dependents and held answer from the Rust change command, and the usage names them",scratch(async directory=>{
 const root=join(directory,"live");crate(root);const out:string[]=[];
 expect(await runBrokenCliV1(root,["dependents","base","--lang=en"],{},line=>out.push(line))).toBe(0);
 expect(out[0]).toMatch(/^base: 1 direct dependents, 1 in total, interface digest [0-9a-f]{16}$/u);expect(out[1]).toBe("  1 user (✏️s/user)");
 out.length=0;
 expect(await runBrokenCliV1(root,["unknown","--lang=en"],{},line=>out.push(line))).toBe(2);expect(out[0]).toContain("dependents <crate|file>");
}));
