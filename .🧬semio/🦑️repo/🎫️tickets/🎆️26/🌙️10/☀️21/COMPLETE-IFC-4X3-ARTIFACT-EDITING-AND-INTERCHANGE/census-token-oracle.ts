import {readFileSync} from 'node:fs';
import _ from 'lodash';
import {strict as assert} from 'node:assert';
const cases=JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/census-token-cases.json",'utf8')).cases;
for(const row of cases){
 const chunks=row.source.match(/#[0-9]+|[A-Z_][A-Z_0-9-]*|[(),=;$*]/g)??[];
 assert.equal(chunks.join(''), row.source);
 const entities=_.sum(_.zipWith(chunks, ['', ...chunks], (x,previous)=>x==='=' && previous.startsWith('#') ? 1:0));
 const actual={entities,references:_.sumBy(chunks,x=>x.startsWith('#')?1:0),lists:_.sumBy(chunks,x=>x==='('?1:0),tokens:chunks.length};
 assert.deepEqual(actual,{entities:row.entities,references:row.references,lists:row.lists,tokens:row.tokens});
}
console.log('census token vectors:', cases.length, 'passed');
