/** 🔬 Independently audits exact decimal incidence on two official tessellations. */
import assert from "node:assert/strict";import {createRequire} from "node:module";import {resolve} from "node:path";
const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
const dir=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert".replace("🔖️4x3","🔖️4x3"));
const sub=(a:bigint[],b:bigint[])=>a.map((n,i)=>n-b[i]!);const cross=(a:bigint[],b:bigint[])=>[a[1]!*b[2]!-a[2]!*b[1]!,a[2]!*b[0]!-a[0]!*b[2]!,a[0]!*b[1]!-a[1]!*b[0]!];const dot=(a:bigint[],b:bigint[])=>a.reduce((s,n,i)=>s+n*b[i]!,0n);const key=(p:bigint[])=>p.join(',');
for(const [file,id] of [["Building-Structural.ifc",84],["Building-Hvac.ifc",108]] as const){
 const data=await Bun.file(resolve(dir,file)).text(),m=api.OpenModel(new TextEncoder().encode(data));try{const row=api.GetLine(m,id),coords=api.GetLine(m,row.Coordinates.value).CoordList.map((p:any[])=>p.map(x=>BigInt(Math.round(x.value*1000)))),tris=row.CoordIndex.map((t:any[])=>t.map(x=>x.value-1)),points=[...new Map(coords.map((p:bigint[])=>[key(p),p])).values()] as bigint[][],edges=new Map<string,{n:number,d:number}>();let zero=0,split=0;const witnesses:any[]=[];
 const line=data.split("\n").find(line=>line.startsWith("#"+row.Coordinates.value+"="));assert.ok(line);
 const content=line.slice(line.indexOf("((")+2,line.lastIndexOf("))")),tokens=[...content.matchAll(/[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[Ee][+-]?\d+)?/g)].map(x=>x[0]);
 assert.equal(tokens.length,coords.length*3);
 for(let i=0;i<tokens.length;i++){const text=tokens[i]!,match=/^([+-]?)(\d+)\.(\d{0,3})$/.exec(text);assert.ok(match);const signed=(match[1]==="-"?-1n:1n)*(BigInt(match[2]!)*1000n+BigInt((match[3]!+"000").slice(0,3)));assert.equal(coords[Math.floor(i/3)]![i%3],signed);}
 for(const ids of tris){const p=ids.map((i:number)=>coords[i]),u=sub(p[1],p[0]),v=sub(p[2],p[0]);if(cross(u,v).every(n=>n===0n)){zero++;continue;}
  for(let i=0;i<3;i++){const a=p[i],b=p[(i+1)%3],ab=sub(b,a),length=dot(ab,ab),parts=points.map(q=>({q,t:dot(sub(q,a),ab)})).filter(({q,t})=>t>0n&&t<length&&cross(ab,sub(q,a)).every(n=>n===0n)).sort((x,y)=>x.t<y.t?-1:x.t>y.t?1:0);if(parts.length){split++;witnesses.push({triangle:ids.map((n:number)=>n+1),edge:i+1,points:parts.map(x=>coords.findIndex((v:bigint[])=>key(v)===key(x.q))+1)});}const chain=[a,...parts.map(x=>x.q),b];for(let j=1;j<chain.length;j++){const a=key(chain[j-1]),b=key(chain[j]),k=a<b?a+'|'+b:b+'|'+a,prior=edges.get(k)??{n:0,d:0};prior.n++;prior.d+=a<b?1:-1;edges.set(k,prior);}}
 }
 console.log(JSON.stringify({file,id,triangles:tris.length,zero,segments:edges.size,splitEdges:split,witnesses,badIncidence:[...edges.values()].filter(x=>x.n!==2).length,badWinding:[...edges.values()].filter(x=>x.d!==0).length}));
 }finally{api.CloseModel(m)}
}api.Dispose();
