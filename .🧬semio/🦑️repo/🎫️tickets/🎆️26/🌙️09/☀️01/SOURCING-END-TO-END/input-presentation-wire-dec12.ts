import { strict as assert } from 'node:assert';
import Ajv from 'ajv';
import { RetainedUiTypedCursor } from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧾️typed/🟦️.ts';
import fixture from '../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧵️retained/📦️wire/🧪️tests/🧫️fixtures/🧾️typed/🔣️.json';
const row=fixture.components.find(item=>item.wire.type==='input' && 'presentation' in item.wire);
assert(row); const wire=row.wire;
assert(new Ajv().validate({type:'object',required:['type','value','presentation'],additionalProperties:false,properties:{type:{const:'input'},value:{type:'string'},presentation:{type:'string'}}},wire));
const utf8=new TextEncoder();const text=(value:string)=>{const a=utf8.encode(value);assert(a.length<128);return [7,a.length,...a]};
for (const [presentation,expected] of [["code","code"],["",""],[null,null]] as const) {
 const pairs = [["type","input"],["value","x"],...(presentation===null?[]:[["presentation",presentation]])].sort(([a],[b])=>a.localeCompare(b));
 const bytes=Uint8Array.from([0,1,1,17,16,pairs.length,...pairs.flatMap(([key,value])=>[...text(key),...text(value)])]);
 const cursor=new RetainedUiTypedCursor(bytes,'component');let ready=false;for(let i=0;i<10000;i++){const step=cursor.advance({maxItems:1,maxBytes:4096});if(step.kind==='rejected')throw Error(cursor.failure??'rejected');if(step.kind==='ready'){ready=true;break;}}
 assert(ready);const owner=cursor.takeResult();assert(owner);assert.deepEqual(owner.value,{...row.expected,presentation:expected});const close=owner.beginClose();while(!close.terminalIsEmpty())close.advance({maxItems:1,maxBytes:4096});cursor.beginClose();while(cursor.closeStep({maxItems:1,maxBytes:4096}).kind!=='complete'){}
}
console.log('presentation native typed wire passed');
