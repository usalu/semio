import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const file=(path:string)=>pathToFileURL(resolve(process.cwd(),path)).href;

test("captured selection rejects each missing Sourcing component",async()=>{
 const {requirePreparedSessionSelectionV1}=await import(file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts")),ids=["sourcing","sourcing-module-beams","sourcing-module-slabs","sourcing-module-windows"],entries=ids.map(pluginId=>({pluginId,dependsOn:pluginId==="sourcing"?ids.slice(1):[]})),session={registryPluginId:"sourcing",plugins:ids.map(pluginId=>({pluginId}))},db=new Database(":memory:");
 try{db.run("create table edge(parent text, child text)");for(const id of ids.slice(1))db.run("insert into edge values (?,?)",[ids[0],id]);for(const list of [ids,...ids.map(id=>ids.filter(value=>value!==id))]){const rows=JSON.stringify(list),oracle=list.includes(ids[0])&&(db.query("select count(*) n from edge where parent in (select value from json_each(?)) and child not in (select value from json_each(?))").get(rows,rows) as {n:number}).n===0;let accepted=true;try{requirePreparedSessionSelectionV1({entries} as never,session as never,new Set(list));}catch{accepted=false;}expect(accepted).toBe(oracle);}}finally{db.close();}
});
