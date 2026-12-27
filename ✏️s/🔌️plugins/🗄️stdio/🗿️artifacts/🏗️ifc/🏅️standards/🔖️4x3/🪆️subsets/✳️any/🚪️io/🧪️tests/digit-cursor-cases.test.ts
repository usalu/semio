import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import {takeWhile, sumBy} from 'lodash';
import vectors from './digit-cursor-cases.json' with {type:'json'};

test('STEP digit cursor vectors match independent byte scan',()=>{
 const schema={type:'object',additionalProperties:false,required:['cases'],properties:{cases:{type:'array',minItems:1,items:{type:'object',additionalProperties:false,required:['source','digits','offset'],properties:{source:{type:'string'},digits:{type:'integer',minimum:0},offset:{type:'integer',minimum:0}}}}}};
 expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
 for(const row of vectors.cases){const prefix=takeWhile([...Buffer.from(row.source,'utf8')],byte=>byte<32||byte===127||byte>=48&&byte<=57);const offset=prefix.length,digits=sumBy(prefix,byte=>Number(byte>=48&&byte<=57));expect({offset,digits}).toEqual({offset:row.offset,digits:row.digits});}
});
