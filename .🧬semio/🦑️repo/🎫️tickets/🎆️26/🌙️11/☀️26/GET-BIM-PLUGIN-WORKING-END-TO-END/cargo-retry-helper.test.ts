import {expect,test} from 'bun:test';
import {Database} from 'bun:sqlite';
import Ajv from 'ajv';
import schema from './cargo-retry-helper-vectors.schema.json' with {type:'json'};
import vectors from './cargo-retry-helper-vectors.json' with {type:'json'};

test('owned recovery decision matches independent SQLite',()=>{
 expect(new Ajv({strict:true}).compile(schema)(vectors)).toBe(true);
 const db=new Database(':memory:');
 const query=db.query(`WITH RECURSIVE step(i,c,n,code,full,done) AS (SELECT 0,0,0,json_extract(?1,'$.sequence[0].code'),json_extract(?1,'$.sequence[0].full'),0 UNION ALL SELECT CASE WHEN json_extract(?1,'$.recovery['||c||']')='retry' THEN i+1 ELSE i END,c+1,n+CASE WHEN json_extract(?1,'$.recovery['||c||']')='retry' AND json_extract(?1,'$.sequence['||(i+1)||'].full')=1 THEN 1 ELSE 0 END,CASE json_extract(?1,'$.recovery['||c||']') WHEN 'retry' THEN json_extract(?1,'$.sequence['||(i+1)||'].code') WHEN 'cancel' THEN 130 ELSE code END,CASE json_extract(?1,'$.recovery['||c||']') WHEN 'retry' THEN json_extract(?1,'$.sequence['||(i+1)||'].full') WHEN 'cancel' THEN 0 ELSE full END,CASE WHEN json_extract(?1,'$.recovery['||c||']')='retry' THEN 0 ELSE 1 END FROM step WHERE done=0 AND full=1 AND c<json_extract(?1,'$.retries')) SELECT i+1 AS runs,c AS collections,n AS notices,code,full FROM step ORDER BY c DESC LIMIT 1`);
 try{for(const row of vectors){let i=0,c=0,n=0;let execution=row.sequence[i++]!;while(execution.full&&c<row.retries){const decision=row.recovery[c++];if(decision==='refuse')break;if(decision==='cancel'){execution={code:130,full:false};break;}execution=row.sequence[i++]!;if(execution.full)n++;}const actual={runs:i,collections:c,notices:n,code:execution.code,full:Number(execution.full)},oracle=query.get(JSON.stringify(row));expect(actual,row.name).toEqual({runs:row.runs,collections:row.collections,notices:row.notices,code:row.expectedCode,full:Number(row.expectedFull)});expect(actual,row.name).toEqual(oracle);}}finally{db.close();}
});
