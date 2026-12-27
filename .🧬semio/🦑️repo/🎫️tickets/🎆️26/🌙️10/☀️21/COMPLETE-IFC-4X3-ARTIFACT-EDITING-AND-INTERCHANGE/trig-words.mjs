const bits = new DataView(new ArrayBuffer(8));
const word = value => { bits.setFloat64(0, value); return bits.getBigUint64(0).toString(); };
console.log(JSON.stringify(Array.from({ length: 72 }, (_, i) => { const angle = 2 * Math.PI * i / 72; return [word(Math.sin(angle)), word(Math.cos(angle))]; })));
