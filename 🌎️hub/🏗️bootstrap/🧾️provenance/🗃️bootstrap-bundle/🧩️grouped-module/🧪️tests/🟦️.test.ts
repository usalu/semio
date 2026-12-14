import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {readGroupedPluginModuleV1,encodeGroupedPluginModuleV1} from "../🟦️.ts";
test("grouped module catalog data binds exact factories and content-addressed assets",()=>{
 const ajv=new Ajv({strict:true}),validate=ajv.compile(schema),db=new Database(":memory:");
 try{expect(validate(fixture.data)).toBe(true);for(const row of fixture.cases){const value=structuredClone(fixture.data) as any;switch(row.name){
  case "missing-receipt":value.files=value.files.filter((file:any)=>file.path!=="pdf/a_a.component.json");break;
  case "missing-core":value.files=value.files.filter((file:any)=>file.path!=="pdf/a_a.core.wasm");break;
  case "wrong-receipt":value.files.find((file:any)=>file.path==="pdf/a_a.component.json").sha256="0".repeat(64);break;
  case "wrong-descriptor":value.descriptorSha256="0".repeat(64);break;
  case "wrong-cut":value.sourceCutDigest="0".repeat(64);break;
  case "duplicate-factory":value.factories[1].component="a";break;
  case "overlap-app":value.factories[1].apps=["app-a"];break;
  case "reorder":value.factories.reverse();break;
  case "extra-field":value.secret="x";break;
  case "bad-path":value.files[0].path="../outside";break;
  case "duplicate-path":value.files[1].path=value.files[0].path;break;
  case "unknown-core":value.factories[0].cores=["pdf/other.core.wasm"];break;
  case "wrong-default":value.defaultComponent="other";break;
  case "extra-factory":value.factories.push(structuredClone(value.factories[0]));break;
 }
 const facts=db.query("select count(*) count from json_each(?1) where json_extract(value,'$.path')=?2 and json_extract(value,'$.sha256')=?3").get(JSON.stringify(value.files),"pdf/a_a.component.json",fixture.expected.factories[0]!.receiptSha256) as {count:number};if(["missing-receipt","wrong-receipt"].includes(row.name))expect(facts.count,row.name).toBe(0);
 let accepted=true;try{readGroupedPluginModuleV1(value,fixture.expected);}catch{accepted=false;}expect(accepted,row.name).toBe(row.accepted);if(row.name==="extra-field")expect(validate(value)).toBe(false);if(row.name==="exact")expect(facts.count).toBe(1);
 }}finally{db.close();}
});

import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {blake3Hex} from "@semio-tech/framework-hash";
import {stageGroupedModuleBlobsV1,verifyGroupedModuleBlobsV1} from "../📦️physical/🟦️.ts";
test("physical content addresses reject missing and altered bytes",()=>{
 const base=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"gm-"));
 try{const bytes=Buffer.from(JSON.stringify(fixture.data));const row={path:"pdf/a.js",byteLength:bytes.length,sha256:createHash("sha256").update(bytes).digest("hex"),blake3:blake3Hex(bytes)};expect(()=>verifyGroupedModuleBlobsV1([row],root,()=>{})).toThrow();expect(()=>stageGroupedModuleBlobsV1([row],new Map([[row.path,Buffer.from("wrong")]]),root,()=>{})).toThrow();stageGroupedModuleBlobsV1([row],new Map([[row.path,bytes]]),root,()=>{});expect(()=>verifyGroupedModuleBlobsV1([row],root,()=>{})).not.toThrow();writeFileSync(join(root,row.sha256),Buffer.alloc(bytes.length));expect(()=>verifyGroupedModuleBlobsV1([row],root,()=>{})).toThrow();}finally{rmSync(root,{recursive:true,force:true});}
});

test("grouped manifest is compact canonical JSON with one newline",()=>{const bytes=encodeGroupedPluginModuleV1(fixture.data,fixture.expected),text=new TextDecoder().decode(bytes);expect(text.endsWith("\n")).toBe(true);expect(text.endsWith("\n\n")).toBe(false);const db=new Database(":memory:");try{const result=db.query("select json_valid(?1) valid").get(text) as {valid:number};expect(result.valid).toBe(1);const shuffled=Object.fromEntries(Object.entries(fixture.data).reverse());expect(encodeGroupedPluginModuleV1(shuffled,fixture.expected)).toEqual(bytes);}finally{db.close();}});

import {withRetainedGroupedModuleStagingV1} from "../📤️staging/🟦️.ts";
test("private grouped staging owner is available without activating publication",()=>{expect(typeof withRetainedGroupedModuleStagingV1).toBe("function");});
