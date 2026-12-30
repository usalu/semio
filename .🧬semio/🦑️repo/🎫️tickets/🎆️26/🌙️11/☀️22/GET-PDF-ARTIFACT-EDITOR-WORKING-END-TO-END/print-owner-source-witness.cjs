const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const cases=JSON.parse(fs.readFileSync(path.join(__dirname,'print-owner-source-witness.json'),'utf8'));
for(const c of cases){const source=fs.readFileSync(c.file,'utf8');for(const anchor of c.includes)assert.ok(source.includes(anchor),c.file+': '+anchor);console.log(c.file+': '+c.includes.length+' anchors');}
