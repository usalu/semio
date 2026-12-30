import fs from 'node:fs';
import assert from 'node:assert/strict';
import Ajv from 'ajv';
const root=new URL('.',import.meta.url),vectors=JSON.parse(fs.readFileSync(new URL('selected-media-batch-vectors.json',root))),schema=JSON.parse(fs.readFileSync(new URL('selected-media-batch-response.schema.json',root)));
export function transition(input){
 const owner=(input.child??'A')==='A'&&(input.generation??1)===1&&(input.sequence??1)===1;
 if(!owner)return 'reject';
 if(input.op==='cancel'||input.op==='fail')return 'cleanup';
 if(input.op==='confirm')return input.cleaning?'closed':'reject';
 if(input.op==='ack')return input.outstanding&&(input.batch??1)===1&&(input.ackBytes??11)===11?'ack':'reject';
 if(input.op!=='offer'||input.outstanding||input.lengths.length>3||(!input.terminal&&input.lengths.length===0))return 'reject';
 let offset=0;for(let i=0;i<input.lengths.length;i++){const length=input.lengths[i];if(!Number.isInteger(length)||length<1||length>4096||input.offsets&&input.offsets[i]!==offset)return 'reject';offset+=length;}
 if(input.terminalAt!==undefined&&input.terminalAt!==input.lengths.length-1)return 'reject';
 if(43+input.lengths.length*2+offset>16384)return 'reject';
 return 'offer';
}
const requestSchema=JSON.parse(fs.readFileSync(new URL('selected-media-batch-request.schema.json',root)));
const validateRequest=new Ajv({strict:true}).compile(requestSchema);
const request={kind:'selected-batch-take',handle:{operation:'11',generation:'1'},offset:'0',maximumPages:3};
assert.equal(validateRequest(request),true);assert.equal(validateRequest({...request,maximumPages:4}),false);assert.equal(validateRequest({...request,unknown:true}),false);
const validate=new Ajv({strict:true}).compile(schema);
const response={kind:'selected-media-batch',sequence:'1',operation:'11',generation:'1',batch:'1',offset:'0',pages:[Array(4096).fill(1),Array(4096).fill(2),Array(4096).fill(3)],terminal:false};
assert.equal(validate(response),true);assert.equal(validate({...response,pages:[]}),false);assert.equal(validate({...response,pages:[...response.pages,[1]]}),false);
let frame=new Uint8Array(43+response.pages.reduce((n,page)=>n+2+page.length,0)),view=new DataView(frame.buffer);frame[0]=1;for(const [i,n] of [1n,11n,1n,1n,0n].entries())view.setBigUint64(1+i*8,n,false);frame[41]=3;frame[42]=0;let at=43;for(const page of response.pages){view.setUint16(at,page.length,false);at+=2;frame.set(page,at);at+=page.length}assert.equal(at,12337);assert.ok(at<=16384);
for(const c of vectors.cases)assert.equal(transition(c),c.expected,c.id);

class Owner {
 constructor(){this.offset=0;this.next=1;this.outstanding=null;this.state='live';this.producer='live'}
 offer(input){if(this.state!=='live'||this.outstanding)throw Error('busy');const check=transition({...input,op:'offer'});if(check!=='offer')throw Error('invalid');const lengths=[...input.lengths],start=this.offset;this.outstanding={batch:this.next++,start,lengths,bytes:lengths.reduce((a,b)=>a+b,0),terminal:input.terminal};if(input.terminal)this.producer='closed';return structuredClone(this.outstanding)}
 ack(input){const hold=this.outstanding;if(!hold||input.child!=='A'||input.generation!==1||input.batch!==hold.batch||input.bytes!==hold.bytes)throw Error('ack');this.offset+=hold.bytes;this.outstanding=null;if(hold.terminal)this.state='closed'}
 cancel(child){if(child!=='A')throw Error('owner');if(this.state!=='live')throw Error('closed');this.state='cleanup'}
 confirm(){if(this.state!=='cleanup')throw Error('cleanup');this.outstanding=null;this.producer='closed';this.state='closed'}
 fail(){if(this.state!=='live')throw Error('closed');this.state='cleanup'}
}
const held=new Owner(),first=held.offer({lengths:[4,3],terminal:false});assert.equal(first.start,0);assert.throws(()=>held.offer({lengths:[1],terminal:false}));assert.throws(()=>held.ack({child:'B',generation:1,batch:first.batch,bytes:7}));assert.ok(held.outstanding);held.ack({child:'A',generation:1,batch:first.batch,bytes:7});assert.equal(held.offset,7);assert.throws(()=>held.ack({child:'A',generation:1,batch:first.batch,bytes:7}));const last=held.offer({lengths:[],terminal:true});assert.equal(last.start,7);assert.equal(held.producer,'closed');held.ack({child:'A',generation:1,batch:last.batch,bytes:0});assert.equal(held.state,'closed');
const retiring=new Owner();retiring.offer({lengths:[1],terminal:false});retiring.cancel('A');assert.equal(retiring.state,'cleanup');assert.ok(retiring.outstanding);assert.throws(()=>retiring.offer({lengths:[1],terminal:false}));retiring.confirm();assert.equal(retiring.state,'closed');assert.equal(retiring.outstanding,null);
const failed=new Owner();failed.fail();assert.equal(failed.state,'cleanup');assert.throws(()=>failed.offer({lengths:[1],terminal:false}));failed.confirm();assert.equal(failed.state,'closed');
console.log(vectors.cases.length+' neutral transitions, stateful acknowledgement/cancellation and exact 12337-byte frame passed');
