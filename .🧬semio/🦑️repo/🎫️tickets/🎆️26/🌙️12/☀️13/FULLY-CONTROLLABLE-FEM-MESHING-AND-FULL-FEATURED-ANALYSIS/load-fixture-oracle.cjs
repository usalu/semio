const fs = require('node:fs');
const Ajv = require('ajv');
const path = require('node:path');
const root = '✏️s/🔌️plugins/🏗️fem';
const panel = path.join(root, '🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit');
const read = p => JSON.parse(fs.readFileSync(p, 'utf8'));
const ajv = new Ajv({ strict: false });
const schema = ajv.compile({type:'array',minItems:1,items:{type:'object',required:['kind','id','caseId','dialog','command','seedField','values','label'],properties:{kind:{enum:['node','element','region']},id:{type:'string',minLength:1},caseId:{enum:['dead','live']},dialog:{type:'string',minLength:1},command:{type:'string',minLength:1},seedField:{enum:['nodeId','elementId','regionId']},values:{type:'object'},label:{type:'object',required:['en','de']}}}});
for (const name of ['entity-load-dialogs.json','extra-entity-load-dialogs.json']) { const rows=read(path.join(panel,name)); if(!schema(rows)) throw Error(JSON.stringify(schema.errors)); if(schema([{...rows[0],caseId:'missing'}])) throw Error('case guard'); }
const move = read(path.join(root,'🧪️tests/🧫️fixtures/🧱️field-intent/load-move.json'));
const valid = ajv.compile({type:'array',minItems:2,items:{type:'object',required:['destination','diagnostic'],additionalProperties:false,properties:{destination:{enum:['duplicate','missing']},diagnostic:{enum:['mutation.target-mismatch','mutation.target-missing']}}}});
if(!valid(move)) throw Error(JSON.stringify(valid.errors));
console.log('PASS: load form and move refusal vectors');
const base=path.join(root,'🗿️artifacts');
for(const dimension of ['◻️2d','🧊️3d']) {
 const f=read(path.join(base,dimension,'🏅️standards/🔖️1/🪆️subsets/🌐️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/load-id-scope.json'));
 const source=f.existingCase??f.sourceCase, destination=f.otherCase??f.destinationCase, id=f.duplicateId??f.loadId;
 if(!source || !destination || source===destination || !id || f.duplicateCode!=='mutation.duplicate-id' || f.sameCaseCode!=='mutation.no-op') throw Error('identity fixture');
 const unique=cases=>{const seen=new Set();for(const c of cases)for(const id of c.loads){if(seen.has(id))return false;seen.add(id)}return true};
 const document=[{id:source,loads:[id]},{id:destination,loads:[]}];
 const foreign=[{id:source,loads:[id]}];
 if(!unique(document)||!unique(foreign)||unique([...document,{id:'third',loads:[id]}]))throw Error('document identity scope');
 document[1].loads.push(document[0].loads.pop()); if(!unique(document)||document[1].loads[0]!==id)throw Error('identity move');
}
console.log('PASS: document-wide load IDs, independent documents and move');
