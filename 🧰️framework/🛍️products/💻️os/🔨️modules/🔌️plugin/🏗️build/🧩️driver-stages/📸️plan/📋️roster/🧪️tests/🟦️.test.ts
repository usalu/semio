import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};
import {independentComponentRostersV1} from "../../🟦️.ts";
test("component deployments partition the exact package roster",()=>{
 const ajv=new Ajv({strict:true}),validate=ajv.compile(schema),db=new Database(":memory:");
 try{for(const row of cases){const pass=(members:readonly string[])=>({id:"main",manifest:"/Cargo.toml",target:"wasm32-wasip2",profile:"prototype",packages:members.map(name=>({name,manifest:"/"+name+"/Cargo.toml"}))});const ids=new Set(row.groups.map(g=>g.plugin));let first=true;const select=(selection:ReadonlySet<string>)=>{const members=first?row.full:row.groups.find(g=>selection.has(g.plugin))!.members;first=false;return {passes:[pass(members)]};},primary=(id:string)=>row.groups.find(g=>g.plugin===id)?.primary;
  const valid=(db.query("WITH f AS (SELECT value AS name FROM json_each(?1)), g AS (SELECT json_extract(value, \x27$.plugin\x27) AS plugin,json_extract(value, \x27$.primary\x27) AS primary_name,value FROM json_each(?2)), m AS (SELECT plugin,primary_name,json_each.value AS name FROM g,json_each(g.value, \x27$.members\x27)) SELECT NOT EXISTS(SELECT name FROM f GROUP BY name HAVING count(*)<>1) AND NOT EXISTS(SELECT name FROM m GROUP BY name HAVING count(*)<>1) AND NOT EXISTS(SELECT name FROM f EXCEPT SELECT name FROM m) AND NOT EXISTS(SELECT name FROM m EXCEPT SELECT name FROM f) AND NOT EXISTS(SELECT 1 FROM g WHERE primary_name IS NOT NULL AND NOT EXISTS(SELECT 1 FROM m WHERE m.plugin=g.plugin AND m.name=g.primary_name)) AS valid").get(JSON.stringify(row.full),JSON.stringify(row.groups)) as {valid:number}).valid;expect(Boolean(valid),row.name).toBe(row.expected!==null);
  if(row.expected===null)expect(()=>independentComponentRostersV1(ids,select,primary),row.name).toThrow();else{const actual=independentComponentRostersV1(ids,select,primary);expect(actual.map(x=>x.plugin),row.name).toEqual(row.expected);for(const roster of actual){expect(validate(roster),row.name+JSON.stringify(validate.errors)).toBe(true);const group=row.groups.find(g=>g.plugin===roster.plugin)!;expect(roster.members.map(m=>m.name),row.name).toEqual(row.full.filter(name=>group.members.includes(name)));expect(roster.primary,row.name).toBe(group.primary);}}
 }}finally{db.close();}
});

test("component deployment rejects changed pass context and split passes",()=>{
 const a={name:"a",manifest:"/a/Cargo.toml"},b={name:"b",manifest:"/b/Cargo.toml"},ids=new Set(["plugin"]);
 let first=true;expect(()=>independentComponentRostersV1(ids,()=>first?(first=false,{passes:[{id:"full",packages:[a,b]}]}):{passes:[{id:"other",packages:[a,b]}]})).toThrow();
 first=true;expect(()=>independentComponentRostersV1(ids,()=>first?(first=false,{passes:[{id:"one",packages:[a]},{id:"one",packages:[b]}]}):{passes:[{id:"one",packages:[a,b]}]})).toThrow();
 first=true;expect(()=>independentComponentRostersV1(ids,()=>first?(first=false,{passes:[{id:"one",packages:[a,b]}]}):{passes:[{id:"one",packages:[a,b]}],jobs:["job"]})).toThrow();
});
