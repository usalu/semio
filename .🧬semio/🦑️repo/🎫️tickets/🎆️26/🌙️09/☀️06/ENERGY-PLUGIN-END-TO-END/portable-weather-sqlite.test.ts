import {Database} from "bun:sqlite";
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import fixture from "./portable-weather-sqlite.json";

const schema = {type:"object",required:["chunkBytes","maximumBytes","cases"],properties:{chunkBytes:{const:1024},maximumBytes:{const:8388608},cases:{type:"array",minItems:3,items:{type:"object",required:["name","pin","source","id"],properties:{name:{type:"string"},pin:{enum:["checkpoint","snapshot"]},source:{type:"string"},repeat:{type:"integer",minimum:1},id:{type:"string",minLength:1}},additionalProperties:false}}},additionalProperties:false};
const root=resolve(import.meta.dirname,"../../../../../../..");
const path="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql";

test("the authored SQLite tables preserve pinned weather text and ordered UTF-8 fragments",()=>{
  expect(new Ajv().validate(schema,fixture)).toBe(true);
  const sql=readFileSync(resolve(root,path),"utf8"), db=new Database(":memory:");
  try{
    db.exec("PRAGMA foreign_keys = ON");
    for(const table of ["energy_document","energy_portable_weather_link","energy_portable_weather_chunk"]){
      const statement=sql.split(";\n").find(value=>value.startsWith(`CREATE TABLE ${table} (`));
      expect(statement, table).toBeDefined();
      db.exec(statement!);
    }
    const rootInsert=db.query("INSERT INTO energy_document VALUES ("+Array(27).fill("?").join(",")+")");
    for(const row of fixture.cases){
      const source=row.source.repeat(row.repeat??1), chunks:string[]=[];
      let chunk="";
      for(const char of source){if(Buffer.byteLength(chunk+char)>fixture.chunkBytes){chunks.push(chunk);chunk="";}chunk+=char;}
      if(chunk)chunks.push(chunk);
      expect(Buffer.byteLength(source)).toBeLessThanOrEqual(fixture.maximumBytes);
      const document=[1,"schema","name","version",...Array(6).fill(0),1,1,12,31,2024,...Array(12).fill(0)] as (string|number)[];
      rootInsert.run(...document);
      db.query("INSERT INTO energy_portable_weather_link VALUES (?,?,?,?,?,?,?,?,?,?,?,?)").run(1,"station-zurich","s.stdio.epw","energyplus","*","weather",row.pin,row.pin==="checkpoint"?row.id:null,row.pin==="snapshot"?row.id:null,row.pin==="snapshot"?0:null,row.pin==="snapshot"?42:null,row.pin==="snapshot"?"text/plain":null);
      const insert=db.query("INSERT INTO energy_portable_weather_chunk VALUES (?,?,?,?)");
      chunks.forEach((value,index)=>insert.run(index+1,1,index,value));
      const result=db.query<{value:string},[]>("SELECT text AS value FROM energy_portable_weather_chunk WHERE document_id=1 ORDER BY ordinal").all().map(row=>row.value).join("");
      expect(result).toBe(source);
      expect(db.query<{pin_kind:string},[]>("SELECT pin_kind FROM energy_portable_weather_link").get()?.pin_kind).toBe(row.pin);
      expect(()=>insert.run(999,1,chunks.length,"é".repeat(513))).toThrow();
      expect(()=>insert.run(999,1,chunks.length,"")).toThrow();
      db.exec("DELETE FROM energy_portable_weather_chunk; DELETE FROM energy_portable_weather_link; DELETE FROM energy_document");
    }
    expect(()=>db.query("INSERT INTO energy_portable_weather_chunk VALUES (1,1,0,?)").run("orphan")).toThrow();
  }finally{db.close();}
});
