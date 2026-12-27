import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import vectors from './extent-cases.json' with {type:'json'};

test('STEP source extent vectors use exact UTF-8 bytes',()=>{
 const schema={type:'object',additionalProperties:false,required:['cases'],properties:{cases:{type:'array',minItems:1,items:{type:'object',additionalProperties:false,required:['text','bytes'],properties:{text:{type:'string'},bytes:{type:'integer',minimum:0}}}}}};
 expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
 for(const row of vectors.cases)expect(Buffer.byteLength(row.text,'utf8')).toBe(row.bytes);
});
