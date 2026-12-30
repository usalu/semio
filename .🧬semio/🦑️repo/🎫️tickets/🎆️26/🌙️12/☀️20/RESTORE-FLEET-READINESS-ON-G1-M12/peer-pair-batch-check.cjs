const fs=require('fs');const path=require('path');const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'peer-pair-batch.schema.json'),'utf8'));
const proposal=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
const validate=new Ajv({allErrors:true}).compile(schema);
if(!validate(proposal))throw Error(JSON.stringify(validate.errors));
if(proposal.remoteSet!==null||proposal.rows.length!==2||new Set(proposal.rows.map(row=>row.path)).size!==2)throw Error('pair scope');
console.log('AJV validated the synthetic two-row review proposal');
