import {readFileSync} from "node:fs";
const S=process.env.HOME+"/.cache/semio/cas/v1/o/",rows=readFileSync(process.env.HOME+"/.local/share/semio/rce-logs/20261228/uploads.tsv","utf8").trim().split("\n").map(l=>l.split("\t"));
const want=new Map(rows.filter(r=>+r[3]!>1e6).map(r=>[r[0]!,r]));const refs=new Map<string,string[]>();
for(const l of readFileSync(".cache/b/p/m/fleet/cache-server/v1/.retention/index.snapshot.jsonl","utf8").split("\n")){const m=/^\["([^"]+)"/.exec(l);if(m&&want.has(m[1]!)){refs.set(m[1]!,JSON.parse(l)[3].refs);}}
const T:Record<string,number[]>={},per:Record<string,number>={};
for(const [k,r] of [...want].sort((a,b)=>a[0].slice(-9)<b[0].slice(-9)?-1:1)){
 const g=(r[4]==="archive"?"archive "+(+r[3]!>5e7?">50":+r[3]!>1e7?"10-50":"1-10"):r[4]!);if((per[g]??0)>=(g.includes(">50")?4:10))continue;
 let best:Buffer|undefined;for(const d of refs.get(k)??[]){try{const b=readFileSync(S+d.slice(0,2)+"/"+d.slice(2));if(!best||b.length>best.length)best=b;}catch{}}
 if(!best)continue;per[g]=(per[g]??0)+1;
 const t=T[g]??=[0,0,0,0,0,0];t[0]!+=best.length;
 for(const [i,level] of [[0,1],[1,3]] as const){const a=performance.now(),z=Bun.zstdCompressSync(best,{level});t[1+i*2]!+=z.length;t[2+i*2]!+=performance.now()-a;if(i===0){const c=performance.now();Bun.zstdDecompressSync(z);t[5]!+=performance.now()-c;}}
}
for(const [g,t] of Object.entries(T))console.log(g.padEnd(16),"n",per[g],"MB",(t[0]!/1e6).toFixed(0),"| level 1:",(100*t[1]!/t[0]!).toFixed(0)+"%",(t[0]!/1e3/t[2]!).toFixed(0)+" MB/s","| level 3:",(100*t[3]!/t[0]!).toFixed(0)+"%",(t[0]!/1e3/t[4]!).toFixed(0)+" MB/s","| back",(t[0]!/1e3/t[5]!).toFixed(0)+" MB/s");
