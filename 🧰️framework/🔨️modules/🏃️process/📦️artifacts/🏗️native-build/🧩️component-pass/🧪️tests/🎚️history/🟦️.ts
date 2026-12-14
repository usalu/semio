import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {passHistoryProfileV1} from "../../🟦️.ts";
import {planCargoProfilePolicyV1} from "../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🟦️.ts";
import fixture from "./🔣️.json";
import schema from "./📐️.json";

test("component history uses the selected LTO for isolated and registered workspaces",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");
 try{
  db.exec("create table cases(profile text,package text,lto text)");
  for(const row of fixture.cases)db.query("insert into cases values (?,?,?)").run(row.profile,row.package,row.lto);
  for(const row of fixture.cases){
   const request={version:1,mode:row.profile,target:"wasm32-wasip2",producer:"artifact",operation:"build",compositions:[row.package]};
   const registered=planCargoProfilePolicyV1(request,{owner:"✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/Cargo.toml",kind:"repository"});
   const isolated=planCargoProfilePolicyV1(request,{owner:"hub/Cargo.toml",kind:"isolated"});
   const expected=(db.query("select lto from cases where profile=? and package=?").get(row.profile,row.package) as {lto:string}).lto;
   expect(registered.target.lto as unknown).toBe(expected);expect(isolated.target.lto as unknown).toBe(expected);
   expect(passHistoryProfileV1("/tmp/test-workspace",{manifest:"/tmp/test-workspace/hub/Cargo.toml",profile:row.profile,target:"wasm32-wasip2",packages:[{name:row.package,manifest:"/tmp/test-workspace/hub/p/Cargo.toml"}]})).toBe(expected==="thin"?row.profile:row.profile+"+lto-"+expected);
  }
  expect(()=>planCargoProfilePolicyV1({version:1,mode:"prototype",target:"wasm32-wasip2",producer:"artifact",operation:"build",compositions:["comp-a"]},{owner:"hub/Cargo.toml",kind:"repository"})).toThrow("Registered actual Cargo profile workspace owner required");
 }finally{db.close();}
});
