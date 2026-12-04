import {expect,test} from "bun:test";
import {stagePreparedCutPlaygroundSessionV1,requirePreparedSessionSelectionV1} from "../../../../🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
import {publishPreparedPlaygroundActivationV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

test("forged cut authority cannot stage a session or activation",async()=>{
 await expect(stagePreparedCutPlaygroundSessionV1("/invalid",{} as never,{} as never,{} as never,fixture.variant,fixture.catalog,new Set(["s"]))).rejects.toThrow();
 await expect(publishPreparedPlaygroundActivationV1("/invalid",{} as never,{} as never,{} as never,fixture.variant,fixture.mode as "prototype",fixture.catalog,new Set(["s"]))).rejects.toThrow();
});

import {Database} from "bun:sqlite";

test("partial session selection admits precisely closed declared dependency sets",()=>{
 const entries=[{pluginId:"space",dependsOn:["base"]},{pluginId:"base"},{pluginId:"gis",dependsOn:["stdio"]},{pluginId:"stdio"},{pluginId:"other"}],session={registryPluginId:"space",plugins:entries.map(row=>({pluginId:row.pluginId}))},db=new Database(":memory:");
 try{db.run("create table edge(parent text, child text)");db.run("insert into edge values ('space','base'),('gis','stdio')");for(const {ids,accepted:expected} of fixture.selectionCases){const list:readonly string[]=ids,available=new Set(entries.map(row=>row.pluginId)),oracle=list.includes("space")&&list.every(id=>available.has(id))&&(db.query("select count(*) as n from edge where parent in (select value from json_each(?)) and child not in (select value from json_each(?))").get(JSON.stringify(ids),JSON.stringify(ids)) as {n:number}).n===0;expect(oracle).toBe(expected);let admitted=true;try{requirePreparedSessionSelectionV1({entries} as never,session as never,new Set(ids));}catch{admitted=false;}expect(admitted).toBe(oracle);}}finally{db.close();}
});
