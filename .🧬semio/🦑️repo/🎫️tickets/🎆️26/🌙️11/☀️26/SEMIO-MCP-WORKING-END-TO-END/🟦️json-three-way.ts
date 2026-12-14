/** 🔀️ Key-level three-way merge of a JSON file: restores what HEAD dropped or changed from HEAD~1 unless the live file changed it since HEAD; usage: json-three-way.ts <file> [--forward] (forward: restores what HEAD added over HEAD~1) */
const f=process.argv[2];const sh=async(r:string)=>JSON.parse(await new Response(Bun.spawn(["git","show",`${r}:${f}`]).stdout).text());
const fw=process.argv[3]==="--forward";const [base,theirs,ours]=[await sh(fw?"HEAD~1":"HEAD"),await sh(fw?"HEAD":"HEAD~1"),JSON.parse(await Bun.file(f).text())];
const eq=(a:unknown,b:unknown)=>JSON.stringify(a)===JSON.stringify(b);const obj=(v:unknown)=>!!v&&typeof v==="object"&&!Array.isArray(v);
const merge=(b:any,t:any,o:any):any=>{if(eq(o,b))return t===undefined?o:t;if(!obj(o)||!obj(t))return o;const r:any={};for(const k of new Set([...Object.keys(t),...Object.keys(o)])){const v=k in o?merge(b?.[k],t[k],o[k]):(b&&k in b?undefined:t[k]);if(v!==undefined)r[k]=v;}return r;};
await Bun.write(f,JSON.stringify(merge(base,theirs,ours),null,2)+"\n");
