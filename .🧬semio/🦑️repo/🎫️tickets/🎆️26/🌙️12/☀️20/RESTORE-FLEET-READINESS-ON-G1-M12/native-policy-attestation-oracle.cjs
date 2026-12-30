const fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),Ajv=require('ajv');
const read=p=>JSON.parse(fs.readFileSync(p,'utf8')),here=__dirname,schema=read(path.join(here,'native-policy-attestation.schema.json')),cases=read(path.join(here,'native-policy-attestation.cases.json')),ajv=new Ajv(),test=name=>ajv.compile({$ref:'#/definitions/'+name,definitions:schema.definitions});
if(!test('Cases')(cases))throw Error('invalid cases');const expectedValid=test('Expected'),evidenceValid=test('Evidence'),planPath=process.argv[2],plan=read(planPath),sha=b=>crypto.createHash('sha256').update(b).digest('hex');if(plan.rows.length!==cases.cases.length)throw Error('count');
for(let i=0;i<plan.rows.length;i++){const row=plan.rows[i],data=fs.readFileSync(path.join(path.dirname(planPath),row.file)),documents=data.toString('utf8').split('\0').filter(Boolean);let ok=expectedValid(row.expected)&&evidenceValid(row.evidence)&&sha(data)===row.expected.binarySha256&&JSON.stringify(row.expected)===JSON.stringify(row.evidence);
for(const author of Object.values(plan.authors)){const wanted=JSON.parse(author),copies=documents.filter(doc=>JSON.parse(doc).description===wanted.description);if(!copies.length||copies.some(doc=>doc!==author))ok=false;}
if(cases.cases[i].mode.startsWith('gate-'))ok=expectedValid(row.expected)&&evidenceValid(row.gate)&&JSON.stringify(row.expected)===JSON.stringify(row.gate);
if(ok!==cases.cases[i].expected)throw Error(cases.cases[i].name+': '+ok);}
console.log(JSON.stringify({model:'independent-node-ajv',cases:plan.rows.length,allMatched:true}));
