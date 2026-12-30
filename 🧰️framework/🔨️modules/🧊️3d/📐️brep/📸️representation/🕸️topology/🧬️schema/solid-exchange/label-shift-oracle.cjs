'use strict';
const assert=require('node:assert/strict');
const cases=require('./label-shift-cases.json');
const Decimal=require('decimal.js'); Decimal.set({precision:30});
const limit=(1n<<64n)-1n;
for(const c of cases){const target=BigInt(c.target),next=BigInt(c.sourceNext),labels=c.labels.map(BigInt);let error;
  if(target+next>limit) error='overflow'; else if(labels.some(v=>v>=next || target+v>limit)) error='label';
  const decimalTarget=new Decimal(c.target), decimalNext=new Decimal(c.sourceNext), decimalLimit=new Decimal('18446744073709551615');
  const decimalError=decimalTarget.plus(decimalNext).gt(decimalLimit)?'overflow':c.labels.some(v=>new Decimal(v).gte(decimalNext) || decimalTarget.plus(v).gt(decimalLimit))?'label':undefined;
  assert.equal(error,decimalError);
  if(c.error) assert.equal(error,c.error); else {assert.equal(error,undefined);assert.equal(String(target+next),c.next);assert.equal(decimalTarget.plus(decimalNext).toFixed(),c.next);}
}
console.log('label shifts: '+cases.length+' boundary cases passed');
