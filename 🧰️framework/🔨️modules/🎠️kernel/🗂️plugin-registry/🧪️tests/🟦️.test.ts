import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv/dist/2020";
import schema from "../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧬️schema/🧩️plugin-modules/🔣️.json";
import fixture from "./🔣️topic.json";
import {expandPluginRegistry} from "../🟦️.ts";

test("consumed topic boot agrees with SQLite and the shared cases",()=>{
 const db=new Database(":memory:");
 try{for(const row of fixture.cases){
  db.exec("CREATE TEMP TABLE consumed(topic TEXT); CREATE TEMP TABLE contributed(topic TEXT); CREATE TEMP TABLE events(event TEXT)");
  for(const v of row.consumes)db.query("INSERT INTO consumed VALUES (?)").run(v);
  for(const v of row.contributes)db.query("INSERT INTO contributed VALUES (?)").run(v);
  for(const v of row.events)db.query("INSERT INTO events VALUES (?)").run(v);
  const oracle=db.query<{selected:number},[]>("SELECT EXISTS(SELECT 1 FROM consumed c JOIN contributed p ON p.topic=c.topic WHERE NOT EXISTS(SELECT 1 FROM events) OR EXISTS(SELECT 1 FROM events e WHERE e.event='on-consumed-topic:' || c.topic)) AS selected").get()!.selected===1;
  const actual=expandPluginRegistry([{pluginId:"primary",moduleUrl:"p",consumes:row.consumes},{pluginId:"provider",moduleUrl:"q",contributes:row.contributes,activationEvents:row.events}],"primary").some(x=>x.pluginId==="provider");
  expect(oracle,row.name).toBe(row.selected);expect(actual,row.name).toBe(oracle);
  db.exec("DROP TABLE consumed; DROP TABLE contributed; DROP TABLE events");
 }}finally{db.close();}
});

test("consumed topic syntax agrees with independent JSON Schema validation",()=>{
 const ajv=new Ajv({strict:false});ajv.addSchema(schema);const validate=ajv.getSchema(`${schema.$id}#/$defs/consumedTopicActivation`)!;
 for(const value of ["on-consumed-topic:forms.questionKind","on-consumed-topic:a.b-c"])expect(validate(value)).toBe(true);
 for(const value of ["on-consumed-topic:","on-consumed-topic:forms","on-consumed-topic:forms..x","on-consumed-topic:forms.x y"])expect(validate(value)).toBe(false);
});
