import {expect,test} from "bun:test";
import Ajv from "ajv";
import manifestSchema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {pluginIdsForTag, validPluginTags} from "../🟦️.ts";

test("plugin tag groups match the authored vector and SQLite binary ordering",()=>{
 const db=new Database(":memory:");
 try {
  db.run("CREATE TABLE tags (plugin TEXT NOT NULL, tag TEXT NOT NULL)");
  const insert=db.prepare("INSERT INTO tags VALUES (?, ?)");
  for(const manifest of fixture.manifests)for(const tag of manifest.tags??[])insert.run(manifest.pluginId,tag);
  for(const row of fixture.cases){
   const oracle=db.query("SELECT DISTINCT plugin FROM tags WHERE tag = ? ORDER BY plugin COLLATE BINARY").all(row.tag).map(value=>(value as {plugin:string}).plugin);
   expect(oracle).toEqual(row.expected);
   expect(pluginIdsForTag(fixture.manifests,row.tag)).toEqual(oracle);
  }
 } finally { db.close(); }
});

test("plugin tag validation matches the plugin manifest schema",()=>{
 const oracle=new Ajv({strict:true}).compile(manifestSchema.$defs.PluginTags);
 for(const row of fixture.tagValidation){
  expect(oracle(row.tags)).toBe(row.valid);
  expect(validPluginTags(row.tags)).toBe(row.valid);
 }
});
