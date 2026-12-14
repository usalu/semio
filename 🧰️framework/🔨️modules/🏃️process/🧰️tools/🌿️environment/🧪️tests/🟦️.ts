import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { posix } from "node:path";
import Ajv from "ajv";
import { findToolV1 } from "../../📖️registry/🟦️.ts";
import { registeredEnvironmentV1, toolEnvironmentV1 } from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type:"json" };
import cases from "./🔣️.json" with { type:"json" };

const supplied=(values:Readonly<Record<string,string|null|undefined>>)=>Object.fromEntries(Object.entries(values).map(([name,value])=>[name,value??undefined]));

test("registered tool environment and Windows alias precedence match neutral vectors",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");
 try{
  expect(validate(cases)).toBe(true);
  for(const vector of cases){
   const platform=vector.platform as "win32"|"linux",context={platform,root:"/repo",cacheDirectory:(...segments:string[])=>posix.join("/repo/.🧬semio/🦑️repo/⚡️cache",...segments)};
   const entry=findToolV1(vector.tool)!,ambient=supplied(vector.ambient);
   expect(toolEnvironmentV1(entry,ambient,{},context) as unknown,vector.name).toEqual(vector.base);
   expect(toolEnvironmentV1(entry,ambient,supplied(vector.explicit),context) as unknown,vector.name).toEqual(vector.expected);
   const canonical=registeredEnvironmentV1(ambient,platform);
   for(const [name,value] of Object.entries(vector.lookup)){
    const collation=platform==="win32"?"nocase":"binary";
    const oracle=db.query(`select value from json_each(?1) where key=?2 collate ${collation} order by key collate binary limit 1`).get(JSON.stringify(ambient),name) as {value:string}|null;
    expect(oracle?.value??null,vector.name).toBe(value);
    expect(canonical[platform==="win32"?name.toUpperCase():name]??null,vector.name).toBe(value);
   }
  }
 }finally{db.close();}
});
