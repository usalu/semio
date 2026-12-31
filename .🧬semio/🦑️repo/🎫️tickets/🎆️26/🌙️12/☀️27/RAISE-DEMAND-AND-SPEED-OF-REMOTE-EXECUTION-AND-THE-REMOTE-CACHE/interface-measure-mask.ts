import {readFileSync} from "node:fs";
const U="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔭️interface/🟦️.ts",{interfaceDigestV1,maskRustSourceV1,lexRustV1}=await import(U) as any;
const rows=await Bun.file(process.argv[2]!).json() as any[],n:Record<string,number>={},add=(k:string)=>{n[k]=(n[k]??0)+1;};
const strip=(text:string)=>JSON.stringify((lexRustV1(text)??[]).map((t:any)=>t.text??t.value??t));
const loose=(text:string)=>{let out="",depth=0,i=0;const re=/\bfn\b[^;{}]*(?:\{)/gu;let last=0;for(let m;(m=re.exec(text));){const start=m.index+m[0].length;out+=text.slice(last,start);let d=1;i=start;while(i<text.length&&d>0){const c=text[i++];if(c==="{")d++;else if(c==="}")d--;}last=i;re.lastIndex=i;}return (out+text.slice(last)).replace(/\/\/[^\n]*|\s+/gu," ").replace(/ +/gu," ");};
const pairs=new Map<string,string>();
for(const r of rows){
 const A=new Map<string,string>(r.a),B=new Map<string,string>(r.b),full=[...A.values(),...B.values()].every(Boolean);
 if(full){const d=(m:Map<string,string>)=>interfaceDigestV1([...m].map(([name,path])=>({name,bytes:readFileSync(path)}))),x=d(A),y=d(B),samePaths=[...A.keys()].sort().join()===[...B.keys()].sort().join();add(`crate change, all texts | ${x.digest===y.digest?"interface equal by the rule in the code":samePaths?"interface differs by that rule":"files added or removed"}`);}
 for(const [p,a] of A){const b=B.get(p);if(!a||!b||!p.endsWith(".rs")||pairs.has(a+b))continue;pairs.set(a+b,p);
  const s=readFileSync(a,"utf8"),t=readFileSync(b,"utf8"),ms=maskRustSourceV1(s),mt=maskRustSourceV1(t);
  add(`file pair | ${strip(s)===strip(t)?"1 only comments or layout":ms.masked===mt.masked?"2 only bodies the rule may hide":loose(s)===loose(t)?"3 only bodies, but the rule may not hide them":"4 something outside bodies"}`);}
}
console.log(n);
const probe=lexRustV1("fn a(){1}");console.log("token shape",JSON.stringify(probe)?.slice(0,120));
let shown=0;for(const r of rows){const B=new Map<string,string>(r.b);for(const [p,a] of r.a){const b=B.get(p);if(!a||!b||!p.endsWith(".rs")||shown>=0&&pairs.get(a+b)!==p)continue;pairs.delete(a+b);const s=readFileSync(a,"utf8"),t=readFileSync(b,"utf8");if(loose(s)!==loose(t)&&shown<6){shown++;const x=loose(s),y=loose(t);let i=0;while(x[i]===y[i])i++;console.log("OUTSIDE",r.crate,p.slice(-60),s.length,t.length,"|",x.slice(Math.max(0,i-60),i+90),"<>",y.slice(i,i+90));}}}
