const fs=require('fs');const path=require('path');const crypto=require('crypto');const assert=require('assert').strict;const Ajv=require('ajv');
const root=process.argv[2];if(!root)throw Error('synthetic scratch path required');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'journal-sidecar.schema.json'))),manifest=JSON.parse(fs.readFileSync(path.join(root,'manifest.json'))),cases=JSON.parse(fs.readFileSync(path.join(__dirname,'journal-sidecar-cases.json'))).cases;
const validate=new Ajv({allErrors:true,strict:false}).compile(schema);assert(validate(manifest),JSON.stringify(validate.errors));const bad=structuredClone(manifest);bad.disposition='discard';assert(!validate(bad));
const parse=data=>{
 if(data.length<26||data.length>65536||data.readUInt32BE(0)!==0x00051607||data.readUInt32BE(4)!==0x00020000)return false;
 const filler=data.subarray(8,24);if(!filler.equals(Buffer.alloc(16))&&!filler.equals(Buffer.from('Mac OS X        ','ascii')))return false;
 const count=data.readUInt16BE(24),end=26+12*count;if(count>64||end>data.length)return false;const ids=new Set(),ranges=[];
 for(let i=0;i<count;i++){const at=26+12*i,id=data.readUInt32BE(at),offset=data.readUInt32BE(at+4),length=data.readUInt32BE(at+8);if(!id||ids.has(id)||offset<end||offset>data.length||length>data.length-offset)return false;ids.add(id);if(length)ranges.push([offset,offset+length]);}
 ranges.sort((a,b)=>a[0]-b[0]);return ranges.every((r,i)=>i===0||ranges[i-1][1]<=r[0]);
};
const parserCases=new Set(['none','zero','mac-filler','mac-corrupt','opaque','magic','version','reserved','short','oversized','table-limit','table-short','inside','overflow','overlap','duplicate-id']);
let checked=0;for(const row of cases){if(!parserCases.has(row.mutation))continue;const data=fs.readFileSync(path.join(root,row.name,manifest.sidecars[0].name));assert.equal(parse(data),row.allowed,row.name);checked++;}
const side=manifest.sidecars[0],raw=fs.readFileSync(path.join(root,'valid-v2',side.name));assert.equal(side.name,'._'+side.segment);assert.equal(raw.length,side.bytes);assert.equal(crypto.createHash('sha256').update(raw).digest('hex'),side.sha256);
console.log(`${checked} independent AppleDouble parser cases, AJV and synthetic SHA passed`);
