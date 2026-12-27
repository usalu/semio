import {expect,test} from 'bun:test';
import Ajv from 'ajv';
import {filter,findIndex} from 'lodash';
import vectors from './comment-cursor-cases.json' with {type:'json'};

test('STEP comment vectors match independent delimiter scan',()=>{
 const schema={type:'object',additionalProperties:false,required:['cases'],properties:{cases:{type:'array',minItems:1,items:{type:'object',additionalProperties:false,required:['body','offset','refused'],properties:{body:{type:'string'},offset:{type:'integer',minimum:0},refused:{type:'boolean'}}}}}};
 expect(new Ajv({strict:true}).validate(schema,vectors)).toBe(true);
 for(const row of vectors.cases){const bytes=[...Buffer.from(row.body,'utf8')],visible=filter(bytes.map((byte,offset)=>({byte,offset})),row=>row.byte>=32&&row.byte!==127),end=findIndex(visible,(item,index)=>item.byte===47&&index>0&&visible[index-1]!.byte===42);expect({offset:end<0?bytes.length:visible[end]!.offset+1,refused:end<0}).toEqual({offset:row.offset,refused:row.refused});}
});
