/* Validate the diagnostic packet and neutral negative fixtures with AJV. */
const fs=require('node:fs');
const path=require('node:path');
const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'unsigned-cut-request.schema.json'),'utf8'));
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,'unsigned-cut-request-cases.json'),'utf8'));
const raw=fs.readFileSync(process.argv[2]??0); if(raw.length>1024*1024)throw Error('input bound');
const packet=JSON.parse(raw),validate=new Ajv({allErrors:true,strict:false}).compile(schema);
const receiptSchema=JSON.parse(fs.readFileSync(path.join(__dirname,'recovery-checkpoint.schema.json'),'utf8'));
if(new Ajv({allErrors:true,strict:false}).compile(receiptSchema)(packet))throw Error('request accepted as receipt');
for(const row of cases){
 const sample=structuredClone(packet);
 if(row.operation!=='none'){
  const keys=[...row.path],last=keys.pop(),parent=keys.reduce((value,key)=>value[key],sample);
  if(row.operation==='set')parent[last]=row.value;
  else if(row.operation==='remove')delete parent[last];
  else throw Error('fixture operation');
 }
 if(Boolean(validate(sample))!==row.valid)throw Error('case '+row.name);
}
console.log(JSON.stringify({cases:cases.length,valid:true}));
