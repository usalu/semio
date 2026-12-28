import {readFileSync} from 'node:fs';
import _ from 'lodash';
import {strict as assert} from 'node:assert';
const cases=JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/keyword-cursor-cases.json",'utf8')).cases;
for(const row of cases){
 const physical=_.takeWhile([...Buffer.from(row.source)],b=>b<32||b===127||(b>=65&&b<=90)||(b>=48&&b<=57)||b===95||b===45);
 const meaningful=physical.filter(b=>b>=32&&b!==127);
 const result={offset:physical.length,length:meaningful.length,name:!meaningful.includes(45),prefix:Buffer.from(meaningful.slice(0,32)).toString('ascii')};
 assert.deepEqual(result,{offset:row.offset,length:row.length,name:row.name,prefix:row.prefix});
}
console.log('keyword cursor vectors:',cases.length,'passed');
