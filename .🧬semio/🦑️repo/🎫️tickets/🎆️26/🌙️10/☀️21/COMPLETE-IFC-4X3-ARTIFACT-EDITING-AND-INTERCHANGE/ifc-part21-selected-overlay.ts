/** 🧰 Virtual bounded selection in the neutral Part-21 reader. */
import {createHash} from 'node:crypto';
const addition=String.raw`/** 🔎 Read a bounded set of source records without retaining a duplicate document. */
export async function inspectPart21Selected(text:string,ids:ReadonlySet<bigint>,options:Part21Options&{signal?:AbortSignal;yieldNow?:()=>Promise<void>}={}):Promise<Map<bigint,Part21Record>>{
 if(text.length>1_000_000||ids.size>256||[...ids].some(id=>id<=0n))throw Error('part21-selected: limit');
 const progress=options.progress,signal=options.signal,reader=new Reader(text,{...options,maxInputLength:1_000_000,maxWork:2_000_000,progress:(work,budget)=>{signal?.throwIfAborted();return progress?.(work,budget)??true;}}),out=new Map<bigint,Part21Record>();signal?.throwIfAborted();readHeader(reader);reader.expect('DATA');reader.expect(';');let records=0;
 while(!reader.take('ENDSEC')){if(++records%128===0){signal?.throwIfAborted();await options.yieldNow?.();signal?.throwIfAborted()}reader.expect('#');const id=reader.natural();reader.expect('=');const selected=ids.has(id);let record:Part21Record|undefined,count=0;if(reader.take('(')){while(!reader.take(')')){const item=reader.record();if(++count>64)throw Error('part21-selected: complex-limit');if(selected)record=item}}else{record=reader.record();count=1}reader.expect(';');if(selected){if(count!==1||!record||out.has(id))throw Error('part21-selected: ambiguous');out.set(id,record)}}
 reader.expect(';');reader.expect('END-ISO-10303-21');reader.expect(';');reader.skip();if(reader.at!==text.length)throw Error('part21-selected: trailing');signal?.throwIfAborted();reader.control.finish();return out;
}

`;
export function part21SelectedSource(source:string){if(createHash('sha256').update(source).digest('hex')!=='247ad3ea1c23566c9f5b9c540b6687d7593e3770e601d0f6997f08980c64fd1c')throw Error('Part21 preimage changed');const anchor='/** 📥️ Parses one complete exchange structure with every value and complex record retained. */';if(source.split(anchor).length!==2)throw Error('Part21 anchor changed');return source.replace(anchor,addition+anchor)}
