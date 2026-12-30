const fs=require('fs');const path=require('path');const crypto=require('crypto');const Ajv=require('ajv');
const root=process.argv[2];if(!root)throw Error('synthetic scratch path required');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'cut-prefix.schema.json')));
const manifest=JSON.parse(fs.readFileSync(path.join(root,'manifest.json')));
const validate=new Ajv({allErrors:true}).compile(schema);
if(!validate(manifest))throw Error(JSON.stringify(validate.errors));
const bad=structuredClone(manifest);bad.origins[0].head.events=true;if(validate(bad))throw Error('schema accepted boolean count');
const one=manifest.origins[0],dir=path.join(root,'exact','v1','origins',one.origin);
const sha=data=>crypto.createHash('sha256').update(data).digest('hex');
if(sha(fs.readFileSync(path.join(dir,'head.json')))!==one.headSha256)throw Error('head mismatch');
for(const s of one.segments){const data=fs.readFileSync(path.join(dir,'segments',String(s.number).padStart(12,'0')+'.jsonl'));if(data.length!==s.bytes||sha(data)!==s.sha256)throw Error('segment mismatch');}
console.log('AJV schema and independent synthetic head and segment hashes passed');
