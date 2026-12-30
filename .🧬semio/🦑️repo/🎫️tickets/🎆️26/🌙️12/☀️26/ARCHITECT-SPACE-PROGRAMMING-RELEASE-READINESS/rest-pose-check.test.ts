import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {worldRigRestPoseNoticeV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🟦️.ts";
test("rig notice reflects presence and explicit locale",()=>{
 const rows=JSON.parse(readFileSync(new URL("./rest-pose-cases.json",import.meta.url),"utf8"));const schema={type:"array",minItems:1,items:{type:"object",required:["rig","locale","notice"],properties:{rig:{type:["string","null"]},locale:{type:"string"},notice:{type:["string","null"]}},additionalProperties:false}};
 expect(new Ajv().validate(schema,rows)).toBe(true);const db=new Database(":memory:");try{const oracle=db.query("SELECT CASE WHEN ? IS NULL THEN NULL WHEN lower(?) LIKE 'de%' THEN 'Das Modell wird in seiner Ruhepose angezeigt.' WHEN lower(?) LIKE 'en%' THEN 'The model is shown in its rest pose.' ELSE 'The model is shown in its rest pose. | Das Modell wird in seiner Ruhepose angezeigt.' END AS notice");for(const row of rows){expect((oracle.get(row.rig,row.locale,row.locale) as {notice:string|null}).notice).toBe(row.notice);expect(worldRigRestPoseNoticeV1(row.rig===null?undefined:row.rig,row.locale)).toBe(row.notice);}}finally{db.close();}
});
