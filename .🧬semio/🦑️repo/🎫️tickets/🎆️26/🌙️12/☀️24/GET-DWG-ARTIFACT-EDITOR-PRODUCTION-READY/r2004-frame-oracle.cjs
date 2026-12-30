const fs = require('node:fs');
const cases = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
function encode(c) {
  const b = [], bits = (n, w) => { for (let i=w-1; i>=0; i--) b.push((n >>> i) & 1); }, byte = n => bits(n, 8);
  if (c.type === 0) bits(2,2); else if (c.type === 256) bits(3,2); else if (c.type < 256) { bits(1,2); byte(c.type); } else { bits(0,2); byte(c.type & 255); byte(c.type >>> 8); }
  const dataEnd = b.length + 32 + 16 + c.data.length;
  for (let i=0;i<4;i++) byte((dataEnd >>> (8*i)) & 255);
  byte(1); byte(c.handle); c.data.forEach(x => b.push(x)); c.handles.forEach(x => b.push(x));
  while (b.length % 8) b.push(1);
  const payload = []; for (let i=0;i<b.length;i+=8) payload.push(b.slice(i,i+8).reduce((a,c)=>a*2+c,0));
  const out = [payload.length & 255, payload.length >>> 8, ...payload];
  let crc = 0xc0c1; for (const x of out) { crc ^= x; for (let i=0;i<8;i++) crc = crc & 1 ? (crc >>> 1) ^ 0xa001 : crc >>> 1; }
  return [...out, crc & 255, crc >>> 8];
}
for (const c of cases) if (JSON.stringify(encode(c)) !== JSON.stringify(c.bytes)) throw Error('frame mismatch');
console.log('verified ' + cases.length + ' frames');
