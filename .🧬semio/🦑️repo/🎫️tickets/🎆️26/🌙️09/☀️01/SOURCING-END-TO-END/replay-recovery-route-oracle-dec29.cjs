const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),Ajv=require('ajv');
const rows=JSON.parse(fs.readFileSync(path.join(__dirname,'replay-recovery-route-dec29.json'),'utf8')).cases;
const accepts=new Ajv().compile({type:'object',required:['closing','taskClose','pending'],properties:{closing:{type:'boolean'},taskClose:{type:'boolean'},pending:{const:true}},anyOf:[{properties:{closing:{const:true}}},{properties:{taskClose:{const:true}}}]});
for(const row of rows)assert.equal(accepts(row),row.recover);
console.log('validated '+rows.length+' recovery routes with Ajv');
