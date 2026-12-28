import {test,expect} from 'bun:test';
import {isUtf8} from 'node:buffer';
import {map} from 'lodash';
import vectors from './utf8-cursor-cases.json' with {type:'json'};
test('UTF-8 byte vectors match independent validators',()=>{
 for(const row of vectors.cases){const bytes=Uint8Array.from(map(row.bytes));let accepted=true;try{new TextDecoder('utf-8',{fatal:true}).decode(bytes);}catch{accepted=false;}expect(accepted).toBe(row.valid);expect(isUtf8(bytes)).toBe(row.valid);}
});
