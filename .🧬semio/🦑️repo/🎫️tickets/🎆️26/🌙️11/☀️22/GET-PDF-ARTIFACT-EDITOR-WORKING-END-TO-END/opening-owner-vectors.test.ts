import {test,expect} from 'bun:test';
import vectors from './opening-owner-vectors.json';
const {openingCountersV1}=await import(process.cwd()+'/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/💽️browser-documents/🟦️.tsx');
test('neutral ownership cases',()=>{for(const v of vectors){const p={pluginId:'stdio-pdf',instanceId:2,app:{id:'pdf'}};const stalls=v.turns.map(([actor,done])=>({actorId:String(actor),programId:'stdio-pdf',progress:()=>({phase:'pages' as const,done:Number(done),total:10})}));const actual=openingCountersV1({},p,stalls).progress;expect(actual===null?[]:[actual.done]).toEqual(v.expected)}});
