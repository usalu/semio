const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const assert = require('node:assert/strict');
const {stripTypeScriptTypes} = require('node:module');
const source = fs.readFileSync('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📖️admission/🟦️.ts','utf8');
const code = stripTypeScriptTypes(source.slice(source.indexOf('const layout=')),{mode:'transform'}).replace(/^export /gm,'');
const names = ['lstatSync','mkdirSync','readFileSync','renameSync','rmSync','writeFileSync','dirname','isAbsolute','join','resolve','createHash','randomBytes','UNIT_CACHE_POLICY_V1','sha256V1'];
const values = names.map(name => fs[name] ?? path[name] ?? crypto[name] ?? (name === 'UNIT_CACHE_POLICY_V1' ? {layout:{admissions:'a'},namespace:'test'} : undefined));
const api = new Function(...names, code+';return {rememberAdmissionV1,recallAdmissionV1,unitAdmissionMemoV1};')(...values);
const root=path.join(process.cwd(),'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END/🗑️generated/memo');
fs.rmSync(root,{recursive:true,force:true});fs.mkdirSync(root,{recursive:true});
try {
 const input=path.join(root,'file'), absent=path.join(root,'missing'), digest=text=>crypto.createHash('sha256').update(text).digest('hex'), base={inputs:[],cfg:[],environment:null,startedMs:Date.now()}, file=text=>({path:input,kind:'file',digest:digest(text),bytes:Buffer.byteLength(text)});
 fs.writeFileSync(input,'a');
 assert.equal(api.rememberAdmissionV1(root,'aa',{...base,probed:[{path:input,kind:'absent'}]}),false);
 fs.rmSync(input);assert.equal(api.rememberAdmissionV1(root,'ab',{...base,probed:[file('a')]}),false);
 fs.writeFileSync(input,'ab');assert.equal(api.rememberAdmissionV1(root,'ac',{...base,probed:[file('a')]}),false);
 assert.equal(api.rememberAdmissionV1(root,'ad',{...base,inputs:[{path:input,digest:digest('a'),bytes:1}],probed:[file('ab')]}),false);
 const rows=[file('ab'),{path:absent,kind:'absent'}];assert.equal(api.rememberAdmissionV1(root,'ae',{...base,probed:rows}),true);assert.deepEqual(api.recallAdmissionV1(root,'ae').probed,[...rows].sort((a,b)=>a.path<b.path?-1:1));
 fs.writeFileSync(absent,'x');assert.equal(api.recallAdmissionV1(root,'ae'),undefined);fs.rmSync(absent);
 const at=String(BigInt(Date.now())*1000000n),stamp=p=>({path:p,present:true,dev:'1',ino:'2',size:'2',mtimeNs:at,ctimeNs:at});
 assert.equal(api.rememberAdmissionV1(root,'af',{...base,probed:[file('ab')]},stamp),true);assert.ok(api.recallAdmissionV1(root,'af',stamp));fs.writeFileSync(input,'xy');assert.equal(api.recallAdmissionV1(root,'af',stamp),undefined);
 const legacy=path.join(root,'a','af','af.json'),record=JSON.parse(fs.readFileSync(legacy));record.version=1;delete record.probed;fs.writeFileSync(legacy,JSON.stringify(record));assert.equal(api.recallAdmissionV1(root,'af',stamp),undefined);
 console.log('memo probe checks passed');
} finally {fs.rmSync(root,{recursive:true,force:true});}
