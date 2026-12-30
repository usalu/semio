const fs=require('fs');const path=require('path');const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'converge-observation.schema.json'),'utf8'));
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'converge-observation.cases.json'),'utf8'));
const valid=new Ajv({allErrors:true}).compile(schema);if(!valid(fixture))throw Error(JSON.stringify(valid.errors));
for(const c of fixture.cases){const got=c.observation==='held'?'held':c.observation!=='ready'||c.unknownFields?'incomplete':c.plan==='empty'?'converged':c.plan==='manual'?'blocked':c.healed?'healing':'waiting';if(got!==c.expected)throw Error(c.name);if('expectNotice'in c&&((got==='converged'&&c.previous!=null&&c.previous!=='converged')!==c.expectNotice))throw Error(c.name+' notice');if(c.observation==='held'&&(got==='converged'||c.healed))throw Error(c.name+' held side effects');}
console.log(`AJV and independent classifier checked ${fixture.cases.length} cases`);
