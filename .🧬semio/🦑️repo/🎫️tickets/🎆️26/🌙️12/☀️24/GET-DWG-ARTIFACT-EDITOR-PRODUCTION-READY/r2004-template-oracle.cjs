const fs=require('node:fs');
const cases=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
for(const c of cases){const b=Uint8Array.from(c.bytes),v=new DataView(b.buffer),n=v.getUint16(0,true);const text=new TextDecoder(c.codepage===30?'windows-1252':'utf-8',{fatal:true}).decode(b.slice(2,2+n));if(text!==c.description||v.getUint16(2+n,true)!==(c.measurement==='metric'?1:0)||b.length!==4+n)throw Error('template mismatch');}
console.log('verified '+cases.length+' cases');
