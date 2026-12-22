const form=process.argv[2]!,MB=Number(process.env.MB??100),N=MB*1048576;
let keep:unknown;
const randomFill=(b:Uint8Array)=>{for(let i=0;i<b.length;i+=65536)crypto.getRandomValues(b.subarray(i,Math.min(b.length,i+65536)));};
const touch=(b:Uint8Array)=>{for(let i=0;i<b.length;i+=4096)b[i]=1;};
switch(form){
 case "buffer-random":{const b=Buffer.alloc(N);randomFill(b);keep=b;break;}
 case "buffer-zero-untouched":{keep=Buffer.alloc(N);break;}
 case "buffer-zero-touched":{const b=Buffer.alloc(N);touch(b);keep=b;break;}
 case "buffer-freed":{let b:Buffer|undefined=Buffer.alloc(N);randomFill(b);b=undefined;Bun.gc(true);break;}
 case "js-heap-strings":{const a:number[]=[];for(let i=0;i<N/8;i++)a.push(Math.random());keep=a;break;}
 case "mmap-file-read":{const m=Bun.mmap(process.argv[3]!);let s=0;for(let i=0;i<m.length;i+=4096)s+=m[i]!;keep=[m,s];break;}
 case "mmap-file-dirty":{const m=Bun.mmap(process.argv[3]!,{shared:true});for(let i=0;i<m.length;i+=4096)m[i]=(m[i]!+1)&255;keep=[m,0];break;}
}
(globalThis as unknown as {__keep:unknown}).__keep=keep;
console.log("ready "+form);
let sink=0;setInterval(()=>{const k=(globalThis as unknown as {__keep:unknown}).__keep;if(k instanceof Uint8Array)sink=(sink+k[(sink*4099)%k.length]!+1)|0;},500);
