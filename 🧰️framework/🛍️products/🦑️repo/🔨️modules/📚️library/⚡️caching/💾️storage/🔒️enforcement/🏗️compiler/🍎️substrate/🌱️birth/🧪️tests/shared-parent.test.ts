import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {sharedCompilerParentCandidateV1,trySharedCompilerParentV1} from "../🏪️parent-selection.ts";
import {compilerCheckHealthyV1} from "../♻️retire/🩻️image.ts";
import {decideCompilerLeftoverV1} from "../♻️retire/🪬️adoption.ts";
import rows from "./shared-parent.json" with {type:"json"};
import schema from "./shared-parent.schema.json" with {type:"json"};

test("shared parent recovery requires each fact, independently checked with SQLite",()=>{
 const db=new Database(":memory:");
 try{
  expect(new Ajv().validate(schema,rows)).toBe(true);
  for(const row of rows){
   const oracle=db.query("select ?1 and ?2 and ?3 and ?4 and ?5 as recover").get(row.mounted,row.published,row.committed,row.geometry,row.healthy) as {recover:number};
   expect(sharedCompilerParentCandidateV1(row),row.name).toBe(row.recover);
   expect(Boolean(oracle.recover),row.name).toBe(row.recover);
  }
 }finally{db.close();}
});

test("shared recovery accepts only a successful check of a real disk device",()=>{
 const db=new Database(":memory:");
 try{for(const [device,status] of [["/dev/disk7s2",0],["/dev/disk7s2",1],["/dev/disk7s2",null],["unknown",0]] as const){
  const expected=db.query("select ?1 like '/dev/disk%s%' and ?2 is 0 as healthy").get(device,status) as {healthy:number};
  expect(compilerCheckHealthyV1(device,status)).toBe(Boolean(expected.healthy));
 }}finally{db.close();}
});

test("shared parent verifies inside authenticated recovery and refuses failed custody",async()=>{
 const facts=rows[0]!,events:string[]=[];
 const recover=async(body:(scope:string)=>Promise<string>)=>{events.push("recover");return body("reader");};
 const result=await trySharedCompilerParentV1(facts,recover,async scope=>{events.push("verify:"+scope);return true;},async scope=>{events.push("body:"+scope);return "ok";});
 expect(result).toEqual({selected:true,value:"ok"});
 expect(events).toEqual(["recover","verify:reader","body:reader"]);
 events.length=0;
 expect(await trySharedCompilerParentV1(rows[4]!,recover,async()=>true,async()=>"unexpected")).toEqual({selected:false});
 expect(events).toEqual([]);
 await expect(trySharedCompilerParentV1(facts,recover,async()=>false,async()=>"unexpected")).rejects.toThrow("Verified shared compiler parent required");
 await expect(trySharedCompilerParentV1(facts,async()=>{throw Error("host journal refused");},async()=>true,async()=>"unexpected")).rejects.toThrow("host journal refused");
});

test("an incompatible held parent remains held by the destructive policy",()=>{
 expect(decideCompilerLeftoverV1({kind:"directory",entries:3,mounted:true,published:true,held:true,committed:true,geometry:false,attachable:true,healthy:true})).toBe("held");
});
