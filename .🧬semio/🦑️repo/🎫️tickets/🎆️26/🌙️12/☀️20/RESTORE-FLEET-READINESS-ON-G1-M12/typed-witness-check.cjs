const fs = require('fs');
const crypto = require('crypto');
const Ajv = require('ajv');
const path = require('path');
const receipt = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const schema = JSON.parse(fs.readFileSync(path.join(__dirname, 'typed-witness.schema.json'), 'utf8'));
const valid = new Ajv({allErrors:true}).compile(schema);
const value = receipt.witness;
if (!valid(value)) throw Error(JSON.stringify(valid.errors));
const chunks = [Buffer.from('semio-scoped-typed-witness-v1\0')];
const u64 = n => {if (!Number.isSafeInteger(n) || n < 0) throw Error('integer'); const b=Buffer.alloc(8);b.writeBigUInt64BE(BigInt(n));chunks.push(b);};
const text = s => {const b=Buffer.from(s,'utf8');if (b.toString('utf8')!==s || b.length>65536) throw Error('string');const h=Buffer.alloc(4);h.writeUInt32BE(b.length);chunks.push(h,b);};
const sorted = keys => keys.sort((a,b)=>Buffer.compare(Buffer.from(a),Buffer.from(b)));
text(value.snapshotSha256);
const origins=sorted(Object.keys(value.cursors));u64(origins.length);
for (const origin of origins) {text(origin);u64(value.cursors[origin].segment);u64(value.cursors[origin].bytes);}
const paths=sorted(Object.keys(value.rows));u64(paths.length);
for (const name of paths) {
  if (!name || name.startsWith('/') || name.split('/').some(s=>!s || s==='.' || s==='..')) throw Error('path');
  text(name);const row=value.rows[name];
  if (row===null) {chunks.push(Buffer.from('A'));continue;}
  chunks.push(Buffer.from({put:'P',delete:'D',link:'L'}[row.operation]));text(row.hlc);
  if (row.operation==='put') {text(row.sha256);u64(row.bytes);chunks.push(Buffer.from(row.executable?'1':'0'));}
  else if (row.operation==='link') text(row.target);
}
const bytes=Buffer.concat(chunks),digest=crypto.createHash('sha256').update(bytes).digest('hex');
if (digest!==receipt.witnessSha256 || bytes.length!==receipt.encodingBytes) throw Error('encoder mismatch');
console.log(`AJV and independent Node encoder matched ${paths.length} rows, ${origins.length} cursors: ${digest}`);
