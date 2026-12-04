import {expect,test} from "bun:test";
import { processStepTransitionV1, processReconnectTransitionV1 } from "./🟦️.ts";
import cases from "./🔣️.json";
import Ajv from "ajv";
import { Database } from "bun:sqlite";

test("Process step checkpoints reject stale, substituted and mismatched typed state",()=>{
 const schema={type:"array",minItems:4,items:{type:"object",required:["stage","before","a","b","pass"],properties:{stage:{type:"string"},before:{type:"array"},a:{type:"array"},b:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of cases)expect(processStepTransitionV1(row.stage as never,row.before,row.a,row.b)).toBe(row.pass);
});

import reconnectCases from "./🔌️reconnect.json";

test("Process reconnect requires the offline step identity and a subsequent new step",()=>{
 const schema={type:"array",minItems:8,items:{type:"object",required:["stage","before","a","b","pass"],properties:{stage:{type:"string"},before:{type:"array"},a:{type:"array"},b:{type:"array"},pass:{type:"boolean"}}}};
 expect(new Ajv().validate(schema,reconnectCases)).toBe(true);
 const db=new Database(":memory:");
 const query=db.query(`WITH prior AS (SELECT value, key FROM json_each(?2)), a AS (SELECT value, key FROM json_each(?3)), b AS (SELECT value, key FROM json_each(?4)), all_steps AS (SELECT * FROM prior UNION ALL SELECT * FROM a UNION ALL SELECT * FROM b), valid AS (SELECT NOT EXISTS(SELECT 1 FROM all_steps WHERE json_extract(value,'$.index')<>key OR json_extract(value,'$.kind')<>'Cut' OR json_extract(value,'$.id') NOT GLOB 'step-*') AND (SELECT count(DISTINCT json_extract(value,'$.id')) FROM a)=(SELECT count(*) FROM a) AND (SELECT count(DISTINCT json_extract(value,'$.id')) FROM b)=(SELECT count(*) FROM b) AS ok), eq AS (SELECT ?3=?4 ab, ?2=?3 pa, ?2=?4 pb), additions AS (SELECT (SELECT count(*) FROM b)=(SELECT count(*)+1 FROM prior) AND NOT EXISTS(SELECT 1 FROM prior WHERE NOT EXISTS(SELECT 1 FROM b WHERE json_extract(b.value,'$.id')=json_extract(prior.value,'$.id'))) AS b_added, (SELECT count(*) FROM a)=(SELECT count(*)+1 FROM prior) AND NOT EXISTS(SELECT 1 FROM prior WHERE NOT EXISTS(SELECT 1 FROM a WHERE json_extract(a.value,'$.id')=json_extract(prior.value,'$.id'))) AS a_added) SELECT ok AND CASE ?1 WHEN 'initial' THEN (SELECT count(*) FROM prior)=0 AND (SELECT count(*) FROM a)=0 AND ab WHEN 'offline' THEN pa AND b_added WHEN 'caught-up' THEN pa AND ab WHEN 'after-reconnect' THEN ab AND a_added ELSE 0 END AS result FROM valid,eq,additions`);
 try{for(const row of reconnectCases){const oracle=query.get(row.stage,JSON.stringify(row.before),JSON.stringify(row.a),JSON.stringify(row.b)) as {result:number};expect(Boolean(oracle.result)).toBe(row.pass);expect(processReconnectTransitionV1(row.stage as never,row.before,row.a,row.b)).toBe(Boolean(oracle.result));}}finally{db.close();}
});
