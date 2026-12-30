import { describe, expect, test } from 'bun:test';
import { resolve } from 'node:path';
const { createHeldMediaV1 } = await import(resolve('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛬️media-intake/🟦️.ts'));
const file=(name:string)=>({name}) as File;
const call={action:'insert-image',delivers:'import-local-image',args:{}};
describe('exact held admission',()=>{
 test('a retired drop cannot claim the next file or open a picker',async()=>{
  const held=createHeldMediaV1({claimMs:5}),owner={},foreign={};let first:any,firstLifecycle:any,count=0;
  const inserted=await held.deliver('editor',[{call,file:file('first')},{call,file:file('second')}],(_action,_args,lifecycle)=>{
   const entry={controllerId:'editor',action:'insert-image'};const binding=held.bind(lifecycle,entry,candidate=>candidate===owner);expect(binding.kind).toBe('bound');if(binding.kind!=='bound')throw Error('binding');
   expect(held.reservationFor(entry)).toBe(binding.reservation);
   if(count++===0){first=binding.reservation;firstLifecycle=lifecycle;return {kind:'applied'}}
   expect(held.claim('editor',call.delivers,first,owner).kind).toBe('refused');
   expect(held.bind(firstLifecycle,entry,()=>true).kind).toBe('refused');
   expect(held.claim('editor',call.delivers,binding.reservation,foreign).kind).toBe('refused');
   const claimed=held.claim('editor',call.delivers,binding.reservation,owner);expect(claimed.kind).toBe('held');if(claimed.kind==='held'){expect(claimed.claim.file.name).toBe('second');claimed.claim.settle(true)}
   expect(held.claim('editor',call.delivers,binding.reservation,owner).kind).toBe('refused');return {kind:'applied'};
  });
  expect(inserted).toBe(1);expect(held.claim('editor',call.delivers,undefined,owner).kind).toBe('picker');
 });
});
