import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️factory.json" with {type:"json"};
import {factoryRosterMembersV1} from "../../🟦️.ts";

test("factory deployment is the exact declared member set",()=>{
 const db=new Database(":memory:");try{for(const row of fixture){const valid=(db.query("WITH actual AS (SELECT json_extract(value, '$.name') name,json_extract(value, '$.manifest') manifest FROM json_each(?1)), declared AS (SELECT json_extract(value, '$.package') name,json_extract(value, '$.manifest') manifest FROM json_each(?2) UNION ALL SELECT ?3,?4) SELECT NOT EXISTS(SELECT * FROM actual EXCEPT SELECT * FROM declared) AND NOT EXISTS(SELECT * FROM declared EXCEPT SELECT * FROM actual) ok").get(JSON.stringify(row.members),JSON.stringify(row.roster??[]),row.owner.name,row.owner.manifest) as {ok:number}).ok;expect(Boolean(valid),row.name).toBe(row.expected!==null);if(row.expected===null)expect(()=>factoryRosterMembersV1(row.owner,row.members,row.roster??undefined),row.name).toThrow();else expect(factoryRosterMembersV1(row.owner,row.members,row.roster??undefined).map(v=>v.name),row.name).toEqual(row.expected);}}finally{db.close();}
});
