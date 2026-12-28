import {readFileSync} from 'node:fs';
import _ from 'lodash';
import {strict as assert} from 'node:assert';
const cases=JSON.parse(readFileSync("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/enum-cursor-cases.json",'utf8')).cases;
for(const row of cases){
 const physical=_.takeWhile([...Buffer.from(row.source)],b=>b<32||b===127||(b>=65&&b<=90)||(b>=48&&b<=57)||b===95);
 const meaningful=physical.filter(b=>b>=32&&b!==127);
 const first=meaningful[0]; const result={offset:physical.length,length:meaningful.length,decoded:Buffer.from(meaningful).toString('ascii'),valid:first===95||(first>=65&&first<=90)};
 assert.deepEqual(result,{offset:row.offset,length:row.length,decoded:row.decoded,valid:row.valid});
}
console.log('enum cursor vectors:',cases.length,'passed');
