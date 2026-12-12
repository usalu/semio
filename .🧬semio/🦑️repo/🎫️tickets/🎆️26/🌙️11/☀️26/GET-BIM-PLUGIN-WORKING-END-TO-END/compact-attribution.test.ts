import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import schema from './compact-attribution.schema.json' with {type:'json'};
import vectors from './compact-attribution-vectors.json' with {type:'json'};
import {compactAttributionV1} from './compact-attribution.mjs';

test('idle result and unattributed host changes agree with SQLite',()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(':memory:');
 const query=db.query(`WITH e AS (SELECT value AS row FROM json_each(?1,'$.entries')), selected AS (SELECT row FROM e WHERE json_extract(row,'$.image')=?2), facts AS (SELECT count(*) AS n, sum(CASE WHEN json_extract(row,'$.scope')='image' AND json_extract(row,'$.result')<>'failed' THEN 1 ELSE 0 END) AS valid, max(CASE WHEN json_extract(row,'$.result')='compacted' THEN max(0,json_extract(row,'$.beforeBytes')-json_extract(row,'$.afterBytes')) ELSE 0 END) AS bytes FROM selected), dup AS (SELECT count(*) AS n FROM (SELECT json_extract(row,'$.image') AS id FROM e GROUP BY id HAVING count(*)>1)) SELECT CASE WHEN ?3 IS NOT NULL THEN ?3 WHEN ?4<>0 OR ?1='null' OR json_extract(?1,'$.nonce')<>?5 OR (SELECT n FROM dup)>0 OR facts.n<>1 OR facts.valid<>1 THEN 'failed' WHEN facts.bytes>=?6 THEN 'reclaimed' ELSE 'futile' END AS outcome, CASE WHEN ?3 IS NOT NULL OR ?4<>0 OR ?1='null' OR json_extract(?1,'$.nonce')<>?5 OR (SELECT n FROM dup)>0 OR facts.n<>1 OR facts.valid<>1 THEN 0 ELSE facts.bytes END AS attributed FROM facts`);
 try{for(const row of vectors){const x=row.input;if(x.receipt!==null)expect(validate(x.receipt),row.name).toBe(true);const oracle=query.get(JSON.stringify(x.receipt),x.image,x.termination,x.exitCode,x.nonce,x.usefulBytes) as {outcome:string;attributed:number};const actual=compactAttributionV1(x);expect(actual,row.name).toEqual(row.expected);expect(actual.outcome,row.name).toBe(oracle.outcome);expect(actual.attributedBytes,row.name).toBe(oracle.attributed);expect(actual.rawBytes,row.name).toBe(2000);}}finally{db.close();}
});

test('malformed structured results never receive credit',()=>{
 const validate=new Ajv({strict:true}).compile(schema),input=vectors[0]!.input;
 for(const receipt of [{...input.receipt,extra:1},{...input.receipt,entries:[{image:'rust',scope:'image',result:'compacted',beforeBytes:-1,afterBytes:0}]},{...input.receipt,entries:[{image:'rust',scope:'image',result:'busy',beforeBytes:200,afterBytes:0}]}]){
  expect(validate(receipt)).toBe(false);expect(compactAttributionV1({...input,receipt}).outcome).toBe('failed');
 }
});
