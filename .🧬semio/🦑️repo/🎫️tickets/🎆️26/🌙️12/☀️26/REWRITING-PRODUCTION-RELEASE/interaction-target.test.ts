import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./interaction-target-cases.json" with {type:"json"};
import {interactionTargetV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪟️spawned-program/interaction-target.ts";

test("interaction output remains with one live program and its own window",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const count=(db.query("select count(*) n from json_each(?1) where json_extract(value,'$.pluginId')=?2 and json_extract(value,'$.appId')=?3 and json_extract(value,'$.instanceId')=?4").get(JSON.stringify(row.spawned),row.source.pluginId,row.source.app.id,row.source.instanceId) as {n:number}).n;if(row.name==='duplicate owner refuses')expect(count).toBe(2);if(row.name==='unique spawned local publication')expect(count).toBe(1);expect(interactionTargetV1(row.primary,row.spawned,row.source,row.addressed,row.published),row.name).toEqual(row.expected);}}finally{db.close();}
});
