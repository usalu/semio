import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🔖️generators.json";
import {generatedPrerequisiteArgumentsV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts";

test("scoped generator scan includes missing selected mounts only",async()=>{
 const scratch=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated");mkdirSync(scratch,{recursive:true});const root=mkdtempSync(join(scratch,"scope-")),db=new Database(":memory:");
 try{db.run("create table owners(target text, selected integer, missing integer)");for(const row of fixture.rows){const dir=join(root,row.directory);mkdirSync(join(dir,"src"),{recursive:true});writeFileSync(join(dir,"📋️project.json"),JSON.stringify({name:row.target.split(":")[0],targets:{generate:{outputs:["{projectRoot}/🤖️generated"]}}}));writeFileSync(join(dir,"src","🦀️.rs"),'#[path = "../🤖️generated/value.rs"] mod generated;');if(!row.missing){mkdirSync(join(dir,"🤖️generated"));writeFileSync(join(dir,"🤖️generated","value.rs"),"");}db.run("insert into owners values(?,?,?)",[row.target,Number(row.selected),Number(row.missing)]);}
 const allowed=new Set(fixture.rows.filter(row=>row.selected).map(row=>row.target));const actual=await generatedPrerequisiteArgumentsV1(root,{},allowed);const expected=db.query<{target:string},[]>("select target from owners where selected=1 and missing=1 order by target").all().map(row=>["run",row.target]);expect(actual).toEqual(expected);expect(actual).toEqual([["run","@fixture/layout:generate"]]);
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
