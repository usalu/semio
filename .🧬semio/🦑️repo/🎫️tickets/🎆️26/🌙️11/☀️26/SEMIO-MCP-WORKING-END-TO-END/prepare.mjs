import fs from 'node:fs'
const b=fs.readFileSync(process.argv[2])
let i=8
function size(){let v=0,n=0;for(;;){const x=b[i++];v|=(x&127)<<n;if(x<128)return v;n+=7}}
let h=8,bytes
while(h<b.length){i=h;const kind=b[i++],len=size();if(kind===1&&len>1000000){bytes=b.subarray(i,i+len);break}h=i+len}
const mod=new WebAssembly.Module(bytes),imports={}
let e
for(const x of WebAssembly.Module.imports(mod)){
 const group=imports[x.module]??={}
 group[x.name]=(...args)=>{
 if(x.name.includes("check-write")){const d=new DataView(e.memory.buffer);d.setUint32(args[1],0,true);d.setBigUint64(args[1]+8,4096n,true);return}
 if(x.name.includes("flush")){new DataView(e.memory.buffer).setUint32(args.at(-1),0,true);return}
 if(x.name.includes("get-stderr"))return 2
 if(x.name.includes("write")){let [fd,p,n,r]=args;process.stdout.write(Buffer.from(e.memory.buffer,p,Math.min(n,4096)));if(r)new DataView(e.memory.buffer).setUint32(r,0,true);return}
 return 0
 }
}
e=new WebAssembly.Instance(mod,imports).exports
const key=Object.keys(e).find(x=>x.includes("prepare_actor"))
console.log(key,e[key]?.())
