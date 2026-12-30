import {test,expect} from 'bun:test';
import Ajv2020 from 'ajv/dist/2020';
import protobuf from 'protobufjs/minimal';
import rows from '../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/prepared-header.json';
import schema from '../../../../../../../../🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/prepared-header.schema.json';

test('prepared header neutral vectors agree with protobuf varints and fatal UTF-8',()=>{
 expect(new Ajv2020().validate(schema,rows)).toBe(true);
 for(const row of rows){let result:string|null=null;try{
  const bytes=Uint8Array.from(row.bytes);if(bytes.slice(0,4).toString()!=='128,0,71,0')throw Error('tag');
  const reader=protobuf.Reader.create(bytes.subarray(4));const length=reader.uint32(),prefix=protobuf.Writer.create().uint32(length).finish();
  if(length===0||length>256||prefix.length!==reader.pos||!prefix.every((b,i)=>b===bytes[4+i]))throw Error('length');
  const start=4+reader.pos,end=start+length;if(end>=bytes.length)throw Error('truncated');
  result=new TextDecoder('utf-8',{fatal:true}).decode(bytes.slice(start,end));
 }catch{}expect(result).toBe(row.edit);}
});
