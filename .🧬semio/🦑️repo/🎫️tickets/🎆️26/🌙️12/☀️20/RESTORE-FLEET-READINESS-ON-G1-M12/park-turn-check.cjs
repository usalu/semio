const fs=require('fs');const path=require('path');const Ajv=require('ajv');
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,'park-turn-cases.json'),'utf8'));
const properties={name:{type:'string'},connected:{type:'boolean'},epochMatch:{type:'boolean'},current:{type:'boolean'},park:{enum:['absent','present','invalid','unknown']},retirement:{enum:['active','retired','unknown']},mode:{enum:['active','retired','hold']}};
const validate=new Ajv({allErrors:true}).compile({type:'object',additionalProperties:false,required:['version','cases'],properties:{version:{const:1},cases:{type:'array',items:{type:'object',additionalProperties:false,required:Object.keys(properties),properties}}}});
if(!validate(cases))throw Error(JSON.stringify(validate.errors));
for(const row of cases.cases){let actual='hold';if(row.connected&&row.epochMatch&&row.current&&row.park==='absent'&&row.retirement!=='unknown')actual=row.retirement;if(actual!==row.mode)throw Error(row.name);}
console.log(`${cases.cases.length} AJV and independent specification checks passed; native daemon not run`);
