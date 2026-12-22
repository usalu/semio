import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync,existsSync} from "node:fs";
import {join,resolve} from "node:path";
import cases from "./🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {selectedLaneArgumentsV1,selectedLaneV1} from "../🟦️.ts";

test("selected lane operands are closed and independently checked",()=>{
 const db=new Database(":memory:");
 try{for(const row of cases){const lane=row.args[row.args.indexOf("--lane")+1],valid=lane!==undefined&&lane!=="g"&&Boolean((db.query("SELECT length(?1) BETWEEN 1 AND 12 AND ?1 NOT GLOB ?2 AS ok").get(lane,"*[^a-z0-9]*") as {ok:number}).ok);if("error" in row){expect(()=>selectedLaneArgumentsV1(row.args)).toThrow();continue;}expect(selectedLaneArgumentsV1(row.args)??null).toBe(row.lane);if(row.lane!==null)expect(valid).toBe(true);}}finally{db.close();}
});

test("selected lane plan rejects absent or mismatched evidence and preserves held lane",()=>{
 const parent=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(parent,{recursive:true});const root=mkdtempSync(join(parent,"selected-lane-"));
 try{expect(()=>selectedLaneV1(root,"p123",false)).toThrow();const lane=join(root,"l","p123");mkdirSync(lane,{recursive:true});writeFileSync(join(lane,"lane.json"),JSON.stringify({version:1,id:"other",createdMs:1}));expect(()=>selectedLaneV1(root,"p123",false)).toThrow();writeFileSync(join(lane,"lane.json"),JSON.stringify({version:1,id:"p123",createdMs:1,holdUntilMs:Date.now()+60000}));expect(selectedLaneV1(root,"p123",false)).toMatchObject({eligible:false,removed:false,reason:"held"});expect(selectedLaneV1(root,"p123",true)).toMatchObject({eligible:false,removed:false,reason:"held"});expect(existsSync(lane)).toBe(true);}finally{rmSync(root,{recursive:true,force:true});}
});


test("exact eligible fixture is planned without removal and retired by the custody owner",()=>{
 const parent=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(parent,{recursive:true});const root=mkdtempSync(join(parent,"selected-lane-"));
 try{const lane=join(root,"l","p456");mkdirSync(lane,{recursive:true});writeFileSync(join(lane,"lane.json"),JSON.stringify({version:1,id:"p456",createdMs:1}));const plan=selectedLaneV1(root,"p456",false);expect(plan).toMatchObject({eligible:true,removed:false,reason:"eligible"});expect(validateJsonSchemaSubset(schema.$defs.Result,plan,schema)).toEqual([]);expect(existsSync(lane)).toBe(true);const result=selectedLaneV1(root,"p456",true);expect(result).toMatchObject({eligible:true,removed:true,reason:"removed"});expect(validateJsonSchemaSubset(schema.$defs.Result,result,schema)).toEqual([]);expect(existsSync(lane)).toBe(false);}finally{rmSync(root,{recursive:true,force:true});}
});
