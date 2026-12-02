import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,symlinkSync,unlinkSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {captureCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from "../🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./verify-cancel.json" with {type:"json"};

test("verification reports progress and refuses a cancelled copy observation",async()=>{
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"verify-")),stop=new AbortController(),reason=Error("verification cancelled");
 const db=new Database(":memory:");try{expect(new Ajv().validate({type:"object",required:["version","files","cancelAfter"],properties:{version:{const:1},files:{type:"array",items:{type:"object",required:["name","text"],properties:{name:{type:"string"},text:{type:"string"}},additionalProperties:false}},cancelAfter:{type:"integer",minimum:1}},additionalProperties:false},fixture)).toBe(true);for(const file of fixture.files)writeFileSync(join(root,file.name),file.text);const snapshot=await captureCheckoutSnapshotV1({workspace:root,entries:fixture.files.map(file=>file.name)});let progress=0;await expect(verifyCheckoutSnapshotV1(snapshot.root,{signal:stop.signal,onProgress:()=>{if(++progress===fixture.cancelAfter)stop.abort(reason);}})).rejects.toBe(reason);expect(progress).toBe((db.query("select ? as count").get(fixture.cancelAfter)as{count:number}).count);expect((await verifyCheckoutSnapshotV1(snapshot.root)).ok).toBe(true);}finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("strict copied-source verification refuses a changed symbolic link",async()=>{
 if(process.platform==="win32")return;
 const base=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated");mkdirSync(base,{recursive:true});const root=mkdtempSync(join(base,"verify-"));
 try{for(const file of fixture.files)writeFileSync(join(root,file.name),file.text);symlinkSync("package.json",join(root,"alias"));const snapshot=await captureCheckoutSnapshotV1({workspace:root,entries:[...fixture.files.map(file=>file.name),"alias"]});expect((await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true})).ok).toBe(true);unlinkSync(join(snapshot.root,"alias"));symlinkSync("Cargo.toml",join(snapshot.root,"alias"));const changed=await verifyCheckoutSnapshotV1(snapshot.root,{strictLinks:true});expect(changed.ok).toBe(false);expect(changed.changed).toContain("alias");}finally{rmSync(root,{recursive:true,force:true});}
});
