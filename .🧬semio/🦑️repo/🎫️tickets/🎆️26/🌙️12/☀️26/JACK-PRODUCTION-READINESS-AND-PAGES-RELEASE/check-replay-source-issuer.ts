import {readFile} from 'node:fs/promises';
import {Database} from 'bun:sqlite';
import {validateJsonSchemaSubset} from '../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts';
const schema=JSON.parse(await readFile(new URL('./replay-source-issuer.schema.json',import.meta.url),'utf8'));
const cases=JSON.parse(await readFile(new URL('./replay-source-issuer.cases.json',import.meta.url),'utf8'));
const errors=validateJsonSchemaSubset(schema,cases,schema);if(errors.length)throw Error('issuer schema: '+JSON.stringify(errors));
const db=new Database(':memory:');
const query=`
WITH transitions(state,event,next) AS (VALUES
 ('vacant','bind','bound'),('bound','select','selected'),('selected','borrow','borrowed'),
 ('borrowed','return','selected'),('selected','beginClose','closing'),('closing','suspend','pending'),
 ('pending','recover','closing'),('closing','close','closed'),('closed','close','closed')),
 rows AS (SELECT value AS j FROM json_each(?,'$.cases')),
 fields AS (SELECT json_extract(j,'$.name') AS name,json_extract(j,'$.state') AS state,json_extract(j,'$.event') AS event,
 json_extract(j,'$.funded') AS funded,json_extract(j,'$.sameSource') AS source,json_extract(j,'$.sameIssuer') AS issuer,
 json_extract(j,'$.sameAction') AS action,json_extract(j,'$.sameLoan') AS loan,json_extract(j,'$.sameBody') AS body,json_extract(j,'$.expected.state') AS expected_state,
 json_extract(j,'$.expected.outcome') AS expected_outcome,json_extract(j,'$.expected.calls') AS expected_calls FROM rows),
 decisions AS (SELECT fields.*,transitions.next,CASE
 WHEN fields.state='closed' AND fields.event='close' THEN 'complete'
 WHEN transitions.next IS NULL THEN 'refused'
 WHEN funded=0 THEN 'waiting'
 WHEN fields.event IN ('select','borrow') AND (source=0 OR issuer=0) THEN 'refused'
 WHEN fields.event='recover' AND (action=0 OR source=0 OR issuer=0 OR loan=0 OR body=0) THEN 'refused'
 WHEN fields.event='suspend' THEN 'pending'
 WHEN fields.event='close' THEN 'complete' ELSE 'progress' END AS outcome
 FROM fields LEFT JOIN transitions ON transitions.state=fields.state AND transitions.event=fields.event),
 observed AS (SELECT *,CASE WHEN outcome IN ('progress','complete','pending') THEN next ELSE state END AS actual_state,
 CASE WHEN outcome IN ('progress','pending') OR (outcome='complete' AND state<>'closed') THEN 1 ELSE 0 END AS calls FROM decisions)
 SELECT name,state,event,actual_state,outcome,calls FROM observed
 WHERE actual_state<>expected_state OR outcome<>expected_outcome OR calls<>expected_calls`;
const failures=db.query(query).all(JSON.stringify(cases));if(failures.length)throw Error('SQLite lifecycle mismatch: '+JSON.stringify(failures));
console.log(JSON.stringify({schema:'validated',oracle:'SQLite',cases:cases.cases.length,mismatches:failures.length}));
