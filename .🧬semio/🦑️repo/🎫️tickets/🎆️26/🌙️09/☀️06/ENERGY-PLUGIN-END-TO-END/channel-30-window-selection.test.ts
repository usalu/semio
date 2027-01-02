import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./channel-30-window-selection.schema.json";
import cases from "./channel-30-window-selection.json";
import {encodeAppCommand} from "../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎛️command-codec/🟦️.ts";
test("selection semantics and native refusal boundary have independent relational witness",()=>{
 expect(new Ajv({strict:false}).validate(schema,cases)).toBe(true);
 const db=new Database(":memory:");db.run("create table owners (generation integer)");
 for(const row of cases){
  db.run("delete from owners");for(const value of row.matches)db.query("insert into owners values (?)").run(value);
  let wire=true;try{encodeAppCommand({SubmitMediaExport:{seq:1n,port:"p",expected_parent_document_id:"d",expected_base_revision:1n,checkpoint_id:row.checkpoint,variant:0,window_id:row.window,window_config_generation:row.generation===null?null:BigInt(row.generation)}})}catch{wire=false}
  const got=db.query(`select case when ?1 is null and ?2 is not null then 'codec-refusal'
    when (?1 is null) <> (?2 is null) or (?1 is not null and ?3 is not null) then 'selection-refusal'
    when ?1 is null then 'unscoped' when (select count(*) from owners)>1 then 'ambiguous'
    when (select count(*) from owners)=0 or (select generation from owners limit 1)<>?2 then 'stale'
    else 'selected' end as result`).get(row.window,row.generation,row.checkpoint) as {result:string};
  expect(got.result).toBe(row.expected);expect(wire).toBe(row.expected!=="codec-refusal");
 }
 db.close();
});
