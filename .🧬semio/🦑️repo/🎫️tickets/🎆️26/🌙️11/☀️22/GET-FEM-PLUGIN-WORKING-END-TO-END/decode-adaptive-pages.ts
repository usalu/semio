import { scanTypedOperationPages } from '../../../../../../../🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts';
const x=await Bun.file(process.argv[2]).json(), found=[];
for(const c of x.calls[0].calls) {const effects=(c.outcome?.ok?.effects??[]).map((e:any)=>e?.val?.payload?.$bytes?{...e,val:{...e.val,payload:Uint8Array.from(Buffer.from(e.val.payload.$bytes,'base64'))}}:e); try{for(const p of scanTypedOperationPages(effects).pages) if([512n,513n,514n,576n].includes(p.token.operation))found.push({seq:c.seq,op:String(p.token.operation),lane:p.lane,payload:new TextDecoder().decode(p.payload).slice(0,250)});}catch{}}
console.log(JSON.stringify(found));
