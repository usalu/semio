const fs=require('node:fs'),Ajv=require('ajv'),stable=require('fast-json-stable-stringify');
const f=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
const fields={type:'object',properties:{mode:{type:'string'},id:{type:'string'},slot:{type:'string'},sequence:{type:'string'}},additionalProperties:false};
const schema={type:'object',required:['cases'],properties:{cases:{type:'array',items:{type:'object',required:['name','first'],properties:{name:{type:'string'},first:fields,second:fields,expected:{enum:['open','add','image']},error:{type:'boolean'},foreign:{type:'boolean'}},additionalProperties:false}}},additionalProperties:false};
const validate=new Ajv().compile(schema);if(!validate(f))throw Error(JSON.stringify(validate.errors));
const identity=x=>({sequence:x.sequence??'42',mode:x.mode??null,id:x.id??null,slot:x.slot??null});
for(const c of f.cases){const a=identity(c.first),b=identity(c.second??c.first),mismatch=c.foreign===true||stable(a)!==stable(b);if(mismatch!==!!c.error)throw Error(c.name+' mismatch');if(!mismatch){const mode=a.mode==='add'?'add':a.mode==='image'?'image':'open';if(mode!==c.expected)throw Error(c.name+' mode')}}
console.log(`Ajv + independent identity oracle: ${f.cases.length} pick cases passed`);
