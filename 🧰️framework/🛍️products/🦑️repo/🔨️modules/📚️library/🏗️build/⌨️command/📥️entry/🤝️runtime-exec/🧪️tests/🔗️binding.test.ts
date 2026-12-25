import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {linkSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {readHeldBindingProjectionV1} from "../🔗️binding/🟦️.ts";
import cases from "./🔗️binding.json" with {type:"json"};

test("only the physical single-link receipt the parent named yields its bindings",()=>{
 const base=mkdtempSync(join(tmpdir(),"semio-binding-")),ajv=new Ajv({strict:true});
 try{
  expect(ajv.validate({type:"array",items:{type:"object",required:["placement","digest","accepted"],additionalProperties:false,properties:{placement:{enum:["file","missing","symlink","hardlink"]},digest:{enum:["exact","other"]},accepted:{type:"boolean"}}}},cases)).toBe(true);
  for(const[index,row]of cases.entries()){
   const root=join(base,String(index)),runtime=join(root,"runtime"),receipt=join(root,"binding.json"),bytes=Buffer.from(JSON.stringify([{kind:"removed",path:"a/b"}]));
   mkdirSync(runtime,{recursive:true});
   if(row.placement==="file")writeFileSync(receipt,bytes);
   if(row.placement==="symlink"||row.placement==="hardlink"){const other=join(root,"other.json");writeFileSync(other,bytes);if(row.placement==="symlink")symlinkSync(other,receipt);else linkSync(other,receipt);}
   const digest=row.digest==="exact"?createHash("sha256").update(bytes).digest("hex"):"0".repeat(64),read=()=>readHeldBindingProjectionV1(runtime,digest);
   if(row.accepted)expect(read()).toEqual([{kind:"removed",path:"a/b"}]);else expect(read).toThrow();
  }
 }finally{rmSync(base,{recursive:true,force:true});}
});
