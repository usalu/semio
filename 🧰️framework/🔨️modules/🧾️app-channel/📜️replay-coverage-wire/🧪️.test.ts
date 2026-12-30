import {test,expect} from 'bun:test';
import Ajv2020 from 'ajv/dist/2020';
import protobuf from 'protobufjs/minimal';
import schema from './🔣️.schema.json';
import wireSchema from './📐️policy.schema.json';
import wirePolicy from './📐️policy.json';
import vectors from './🗃️vectors.json';
import {encodeReplayCommand,decodeReplayCommand,encodeReplayReply,decodeReplayReply,encodeReplayCommandBody,decodeReplayCommandBody,encodeReplayReplyBody,decodeReplayReplyBody,assertReplayReplyMatches} from './🟦️.ts';
const tags:any={begin:0,append:1,seal:2,poll:3,read:4,cancel:5,acknowledge:6},states:any={pending:0,running:1,ready:2,cancelled:3,fault:4};
function input(row:any):any{const result:any={kind:row.name,...row.fields};for(const key of ['seq','inspection','totalBytes','operation','generation','completed','total'])if(key in result)result[key]=BigInt(result[key]);if(result.chunk!==undefined)result.chunk=Uint8Array.from(Buffer.from(result.chunk,'hex'));return result;}
function oracle(row:any):Uint8Array{const f:any=row.fields,w=protobuf.Writer.create().uint64(f.seq).uint32(tags[row.name]);if(row.direction==='command'&&row.name==='begin')w.string(f.document).uint64(f.inspection).uint32(f.frameCount).uint64(f.totalBytes);else{w.uint64(f.operation).uint64(f.generation);if(row.direction==='command'&&row.name==='append')w.uint32(f.ordinal).uint32(f.offset).uint32(f.frameBytes).bytes(Buffer.from(f.chunk,'hex'));else if(row.direction==='command'&&row.name==='read')w.uint32(f.offset).uint32(f.maximumItems);else if(row.direction==='reply'&&row.name==='append')w.uint32(f.acceptedBytes);else if(row.direction==='reply'&&row.name==='poll')w.uint32(states[f.state]).uint64(f.completed).uint64(f.total);else if(row.direction==='reply'&&row.name==='read'){w.uint32(f.offset).uint32(f.indices.length);for(const n of f.indices)w.uint32(n);w.bool(f.done);}}return w.finish();}
test('neutral command and reply corpus matches protobuf wire and round trips exactly',()=>{
 expect(new Ajv2020().validate(schema,vectors)).toBe(true);expect(new Ajv2020().validate(wireSchema,wirePolicy)).toBe(true);
 for(const row of vectors){const value=input(row),expected=Uint8Array.from(Buffer.from(row.hex,'hex'));expect(oracle(row)).toEqual(expected);const encode=row.direction==='command'?encodeReplayCommand:encodeReplayReply,decode=row.direction==='command'?decodeReplayCommand:decodeReplayReply;expect(encode(value)).toEqual(expected);expect(decode(expected)).toEqual(value);expect(()=>decode(Uint8Array.from([...expected,0]))).toThrow();}
});
test('refuses truncated, noncanonical and invalid terminal fields',()=>{
 for(const hex of ['','8000','00ff','000001640001','040402030002000001','040402030002000102','03030203020201','01010203008000'])expect(()=>decodeReplayReply(Uint8Array.from(Buffer.from(hex,'hex')))).toThrow();
});
test('scope and partial acceptance are checked against the exact command',()=>{
 const command:any={kind:'append',seq:7n,operation:8n,generation:9n,ordinal:0,offset:0,frameBytes:3,chunk:Uint8Array.of(1,2,3)};
 assertReplayReplyMatches(command,{kind:'append',seq:7n,operation:8n,generation:9n,acceptedBytes:0});
 for(const reply of [{kind:'append',seq:7n,operation:8n,generation:9n,acceptedBytes:4},{kind:'append',seq:8n,operation:8n,generation:9n,acceptedBytes:1},{kind:'append',seq:7n,operation:8n,generation:10n,acceptedBytes:1}])expect(()=>assertReplayReplyMatches(command,reply as any)).toThrow();
});
test('refuses out-of-bound input and nonterminal empty pages',()=>{
 const begin:any={kind:'begin',seq:0n,document:'d',inspection:0n,frameCount:1,totalBytes:1n};
 for(const bad of [{...begin,document:''},{...begin,frameCount:4097},{...begin,totalBytes:134217729n},{...begin,seq:18446744073709551616n}])expect(()=>encodeReplayCommand(bad)).toThrow();
 const reply:any={kind:'read',seq:0n,operation:0n,generation:0n,offset:0,indices:[],done:false};expect(()=>encodeReplayReply(reply)).toThrow();
});

test('maximum chunk and exact frame extents round trip without losing a byte',()=>{
 const chunk=Uint8Array.from({length:65536},(_,i)=>(i*31)&255);
 const cmd:any={kind:'append',seq:18446744073709551615n,operation:0n,generation:18446744073709551615n,ordinal:4095,offset:67108864-65536,frameBytes:67108864,chunk};
 const encoded=encodeReplayCommand(cmd),decoded=decodeReplayCommand(encoded);expect(decoded).toEqual(cmd);
 const accepted:any={kind:'append',seq:cmd.seq,operation:0n,generation:cmd.generation,acceptedBytes:65536};expect(()=>assertReplayReplyMatches(cmd,accepted)).not.toThrow();
 expect(()=>encodeReplayCommand({...cmd,offset:cmd.offset+1})).toThrow();expect(()=>encodeReplayCommand({...cmd,chunk:new Uint8Array(65537)})).toThrow();
});

test('read pages match exact request and frame bounds',()=>{
 const cmd:any={kind:'read',seq:1n,operation:2n,generation:3n,offset:4,maximumItems:1};
 const good:any={kind:'read',seq:1n,operation:2n,generation:3n,offset:4,indices:[3],done:false};expect(()=>assertReplayReplyMatches(cmd,good,4)).not.toThrow();
 for(const bad of [{...good,offset:5},{...good,indices:[0,1]},{...good,indices:[4]},{...good,indices:[],done:false}])expect(()=>assertReplayReplyMatches(cmd,bad,4)).toThrow();
 const terminal:any={...good,indices:[],done:true};expect(decodeReplayReply(encodeReplayReply(terminal))).toEqual(terminal);
});

test('invalid text, impossible total extent and oversized varints are refused',()=>{
 const cmd:any={kind:'begin',seq:0n,document:'d',inspection:0n,frameCount:1,totalBytes:1n};
 for(const bad of [{...cmd,document:'\ud800'},{...cmd,document:'é'.repeat(129)},{...cmd,totalBytes:67108865n}])expect(()=>encodeReplayCommand(bad)).toThrow();
 expect(()=>decodeReplayCommand(Uint8Array.from(Buffer.from('000001ff000101','hex')))).toThrow();
 expect(()=>decodeReplayReply(Uint8Array.from(Buffer.from('ffffffffffffffffff02000000','hex')))).toThrow();
});

test('standalone body starts at the action and every complete vector carries sequence only outside it',()=>{
 for(const row of vectors){const full=input(row),{seq,...body}=full,reader=protobuf.Reader.create(Uint8Array.from(Buffer.from(row.hex,'hex')));reader.uint64();
  const encode=row.direction==='command'?encodeReplayCommandBody:encodeReplayReplyBody,decode=row.direction==='command'?decodeReplayCommandBody:decodeReplayReplyBody;
  const expected=Uint8Array.from(Buffer.from(row.hex,'hex')).slice(reader.pos);expect(encode(body)).toEqual(expected);expect(decode(expected)).toEqual(body);expect('seq' in decode(expected)).toBe(false);
 }
});

test('the declared total body bound is hard and accommodates its exact maximum append',()=>{
 const cmd:any={kind:'append',operation:18446744073709551615n,generation:18446744073709551615n,ordinal:4095,offset:67108864-65536,frameBytes:67108864,chunk:new Uint8Array(65536)};
 const body=encodeReplayCommandBody(cmd);expect(wirePolicy.maximumBodyBytes).toBe(65600);expect(body.length).toBe(65570);expect(body.length).toBeLessThanOrEqual(wirePolicy.maximumBodyBytes);expect(decodeReplayCommandBody(body)).toEqual(cmd);
 expect(()=>encodeReplayCommandBody({...cmd,seq:1n})).toThrow();expect(()=>decodeReplayCommandBody(new Uint8Array(wirePolicy.maximumBodyBytes+1))).toThrow();expect(()=>decodeReplayReplyBody(new Uint8Array(wirePolicy.maximumBodyBytes+1))).toThrow();
});
