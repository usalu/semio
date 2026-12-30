import {Database} from 'bun:sqlite';
import cases from './cancellation-preparation-cases.json' with {type:'json'};
import {strict as assert} from 'node:assert';
const db=new Database(':memory:');try{const q=db.query("select case when ?='before' and ?=0 and ?=0 then 'resume' when ?='before' and ?=1 and ?=0 then 'cancel' when ?='after' and ?=1 and ? between 0 and 1 then 'resume' when ?='terminal' and ?=1 and ?=1 then 'accept' else 'reject' end as action");for(const r of cases.cases){const {phase:p,steps:s,hooks:h}=r;const got=q.get(p,s,h,p,s,h,p,s,h,p,s,h);assert.equal(got.action,r.expected,r.id)}console.log(JSON.stringify({cases:cases.cases.length,result:'passed'}))}finally{db.close()}
