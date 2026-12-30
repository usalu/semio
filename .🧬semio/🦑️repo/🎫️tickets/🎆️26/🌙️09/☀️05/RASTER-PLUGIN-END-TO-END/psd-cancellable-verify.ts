import fs from 'node:fs';
import path from 'node:path';
import Ajv from 'ajv/dist/2020';
import f from './psd-cancellable-extent.json';
import schema from './psd-cancellable-extent.schema.json';
if (!new Ajv().validate(schema, f)) throw Error('fixture schema');
const file = path.join(import.meta.dir, '🗑️generated', 'psd-cancellable-large.psd');
const fd = fs.openSync(file, 'r'); let at = 0;
function read(n: number) { const b = Buffer.alloc(n); if (fs.readSync(fd, b, 0, n, at) !== n) throw Error('truncated'); at += n; return b; }
function n16() { return read(2).readUInt16BE(); }
function n32() { return read(4).readUInt32BE(); }
function check(ok: unknown, what: string): asserts ok { if (!ok) throw Error(what); }
function rows(value: number) {
  for (let y = 0; y < f.height; y++) {
    const b = read(f.rowBytes); let expanded = 0;
    for (let i = 0; i < b.length; i += 2) { check(b[i] === 129 && b[i + 1] === value, 'PackBits run'); expanded += 128; }
    check(expanded === f.width, 'row width');
  }
}
try {
  check(fs.fstatSync(fd).size === f.declaredBytes && f.declaredBytes < f.ingressMaximumBytes, 'file size / ingress');
  const h = read(26); check(h.subarray(0,6).equals(Buffer.from([56,66,80,83,0,1])), 'PSD signature');
  check(h.readUInt16BE(12) === 4 && h.readUInt32BE(14) === f.height && h.readUInt32BE(18) === f.width && h.readUInt16BE(22) === 8 && h.readUInt16BE(24) === 3, 'header');
  check(n32() === 0 && n32() === 0, 'header sections'); const layerSize = n32(), layerEnd = at + layerSize;
  const infoSize = n32(), infoEnd = at + infoSize; check(read(2).readInt16BE() === -1, 'layer count');
  const rect = read(16); check(rect.readInt32BE(0) === 0 && rect.readInt32BE(4) === 0 && rect.readInt32BE(8) === f.height && rect.readInt32BE(12) === f.width, 'layer extent');
  check(n16() === 4, 'layer channels'); const channelSize = 2 + f.height*2 + f.rowBytes*f.height;
  for (const id of [0,1,2,-1]) { check(read(2).readInt16BE() === id && n32() === channelSize, 'channel declaration'); }
  check(read(8).toString('ascii') === '8BIMnorm', 'blend'); check(read(4).equals(Buffer.from([255,0,0,0])), 'layer flags');
  const extra = n32(), extraEnd = at + extra; check(n32() === 0 && n32() === 0, 'mask and ranges');
  const nameLength = read(1)[0]; check(read(nameLength).toString('ascii') === f.expectedLayer, 'name'); read((-(nameLength+1)) & 3); check(at === extraEnd, 'extra length');
  for (const value of f.pixel) { check(n16() === 1, 'RLE'); for (let y=0;y<f.height;y++) check(n16() === f.rowBytes, 'row count'); rows(value); }
  check(at === infoEnd && n32() === 0 && at === layerEnd, 'layer sections');
  check(n16() === 1, 'composite RLE'); for (let i=0;i<4*f.height;i++) check(n16() === f.rowBytes, 'composite row count');
  for (const value of f.pixel) rows(value);
  check(at === f.declaredBytes, 'trailing bytes');
  console.log('verified PSD RLE framing and 16384 rows without decoded planes');
} finally { fs.closeSync(fd); }
