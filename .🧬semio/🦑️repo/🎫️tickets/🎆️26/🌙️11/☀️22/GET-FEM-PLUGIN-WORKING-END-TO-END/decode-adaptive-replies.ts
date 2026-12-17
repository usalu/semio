import { decodeAppFrame } from '../../../../../../../🧰️framework/🔨️modules/🧾️app-channel/🎞️frame-codec/🟦️.ts';
import { decodePackValue } from '../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts';
import { startedTypedOperationV1 } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🏁️operation-settle/🟦️.ts';
const x=await Bun.file(process.argv[2]).json(); let out=[];
for(const c of x.calls[0].calls) for(const e of c.outcome?.ok?.effects??[]) {const b=e?.val?.payload?.$bytes;if(!b)continue;try{const f=decodeAppFrame(Uint8Array.from(Buffer.from(b,'base64')));if(f.Invocation&&[81,82,83,84].includes(Number(f.Invocation.in_reply_to))){let v;try{v=decodePackValue(Uint8Array.from(f.Invocation.output))}catch{};out.push({seq:c.seq,reply:String(f.Invocation.in_reply_to),value:v,started:startedTypedOperationV1(v)});}if(f.OperationCompleted)out.push({seq:c.seq,completion:f.OperationCompleted.operation});}catch{}}
console.log(JSON.stringify(out,(_,v)=>typeof v==='bigint'?v.toString():v));
