const fs = require('node:fs');
const cases = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
for (const c of cases) {
  const decoded = new TextDecoder(c.codepage === 30 ? 'windows-1252' : 'utf-8', { fatal: true }).decode(Uint8Array.from(c.source));
  if (decoded !== c.text) throw Error('codepage mismatch');
  const bits = []; const push = (n, width) => { for (let i=width-1; i>=0; i--) bits.push((n >>> i) & 1); };
  const n = c.source.length;
  if (!n) push(2, 2); else if (n === 256) push(3, 2); else if (n < 256) { push(1, 2); push(n, 8); } else { push(0, 2); push(n & 255, 8); push(n >>> 8, 8); }
  c.source.forEach(b => push(b, 8)); const length = bits.length; while (bits.length % 8) bits.push(0);
  const bytes = []; for (let i=0; i<bits.length; i+=8) bytes.push(bits.slice(i,i+8).reduce((a,b) => a*2+b, 0));
  if (length !== c.bits || JSON.stringify(bytes) !== JSON.stringify(c.bytes)) throw Error('wire mismatch');
}
console.log('verified ' + cases.length + ' cases');
