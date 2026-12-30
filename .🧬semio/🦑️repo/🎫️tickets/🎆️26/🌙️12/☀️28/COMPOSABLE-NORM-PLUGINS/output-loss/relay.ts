const mode=process.argv[2];
const {writeSync}=await import("node:fs");
const child=Bun.spawn([process.execPath,"-e","process.stderr.write('x'.repeat(300000)+'\\n');process.stderr.write('tail\\n')"],{stdio:["inherit","pipe","pipe"]});
let pending="";
for await(const c of child.stderr as any){pending+=Buffer.from(c).toString();const cut=pending.lastIndexOf("\n");if(cut<0)continue;const l=pending.slice(0,cut+1);pending=pending.slice(cut+1);
 if(mode==="cb")await new Promise<void>((ok,no)=>process.stderr.write(l,e=>e?no(e):ok()));else process.stderr.write(l);}
await child.exited;
const s=1;process.exitCode=s;setImmediate(()=>process.exit(s));
