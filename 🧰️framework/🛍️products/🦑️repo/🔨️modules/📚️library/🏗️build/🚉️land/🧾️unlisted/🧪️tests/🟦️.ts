/** 🧪️ Which reads of a source can be listed: an unlisted one makes every changed file an input. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import vectors from "./🔣️.json";
import {landRustReadsV1,landScriptReadsV1} from "../🟦️.ts";

const scratch=(work:(root:string)=>void)=>{const root=mkdtempSync(join(tmpdir(),"unlisted-"));try{for(const [file,text] of Object.entries(vectors.files)){mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);}work(root);}finally{rmSync(root,{recursive:true,force:true});}};

test("a Rust source lists its literal includes, also outside its crate, and nothing it computes",()=>scratch(root=>{
 for(const row of vectors.rust)expect(landRustReadsV1(root,row.file,row.text,row.crate),row.text).toEqual({inputs:row.inputs,listed:row.listed});
}));

test("a test source lists its literal joins and no other way into the checkout",()=>scratch(root=>{
 for(const row of vectors.script)expect(landScriptReadsV1(root,"m/🧪️tests/🟦️.ts",row.text),row.text).toEqual({inputs:row.inputs,listed:row.listed});
}));
