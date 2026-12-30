const fs=require('fs');const path=require('path');const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'attended-state.schema.json'),'utf8'));
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,'attended-state.cases.json'),'utf8')).cases;
const validate=new Ajv({allErrors:true}).compile(schema);
const base={version:1,ownerGeneration:'a'.repeat(64),cutPointerSha256:'b'.repeat(64),custodySha256:'c'.repeat(64),markerSha256:'d'.repeat(64),witnessSha256:'e'.repeat(64)};
const canonical=v=>JSON.stringify(Object.fromEntries(Object.entries(v).sort(([a],[b])=>a<b?-1:a>b?1:0)));
for(const c of cases){const v={...base};if(c.mutation==='extra')v.extra=true;if(c.mutation==='missing')delete v.cutPointerSha256;if(c.mutation==='owner')v.ownerGeneration='f'.repeat(64);if(c.mutation==='custody')v.custodySha256='f'.repeat(64);if(c.mutation==='witness')v.witnessSha256='f'.repeat(64);let raw=canonical(v);if(c.mutation==='truncate')raw=raw.slice(0,-1);if(c.mutation==='duplicate')raw=raw.slice(0,-1)+',"version":1}';let got;try{const parsed=JSON.parse(raw);got=!validate(parsed)||canonical(parsed)!==raw?'invalid':canonical(parsed)===canonical(base)?'valid':'mismatch';}catch{got='invalid';}if(got!==c.expected)throw Error(c.name+': '+got);}
console.log(`AJV verified ${cases.length} synthetic receipt cases`);
