'use strict';
const assert=require('node:assert/strict');const b64=require('base64-js');const cases=require('./limit.json');
for(const c of cases){const input=Buffer.alloc(c.bytes);const native=input.toString('base64');assert.equal(b64.fromByteArray(input),native);assert.equal(Buffer.from(native,'base64').length,c.bytes);assert.equal(c.bytes>c.limit,c.tooLarge);assert.equal(b64.toByteArray(native).length,c.bytes);}
console.log('base64 byte limits: '+cases.length+' boundary cases passed');
