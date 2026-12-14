// 🔀️ Compare a flat count-table replay with a sorted-map transcription of warm cancellation.
import assert from 'node:assert/strict';
const buf=new ArrayBuffer(8),view=new DataView(buf);function bits(v){if(v===0)return 0n;view.setFloat64(0,v);return view.getBigUint64(0)}
const key=p=>p.map(bits),cmp=(a,b)=>{for(let i=0;i<a.length;i++){if(a[i]<b[i])return -1;if(a[i]>b[i])return 1}return 0},str=x=>x.map(n=>n.toString(16)).join(':'),from=k=>k.map(n=>{view.setBigUint64(0,n);return view.getFloat64(0)});
function compute(rings,table){if(rings.length>65536||rings.some(r=>r.length<3||r.some(p=>p.some(v=>!Number.isFinite(v)||Math.abs(v)>1e12)))||rings.reduce((n,r)=>n+r.length,0)>262144)return null;
 const map=new Map(),edges=[];let cancelled=false;const find=k=>table?edges.find(e=>cmp(e.k,k)===0):map.get(str(k));
 for(const ring of rings)for(let i=0;i<ring.length;i++){const a=key(ring[i]),b=key(ring[(i+1)%ring.length]);if(cmp(a,b)===0)continue;const rev=find([...b,...a]);if(rev&&rev.n>0){rev.n--;cancelled=true}else{const k=[...a,...b];let e=find(k);if(!e){e={k,n:0};if(table)edges.push(e);else map.set(str(k),e)}e.n++;}}
 if(!cancelled)return null;const all=()=>table?edges:[...map.values()],out=[];
 while(true){const first=all().filter(e=>e.n>0).sort((a,b)=>cmp(a.k,b.k))[0];if(!first)break;const start=first.k.slice(0,2);let current=start,ring=[];
  for(;;){ring.push(from(current));const e=all().filter(e=>e.n>0&&cmp(e.k.slice(0,2),current)===0).sort((a,b)=>cmp(a.k,b.k))[0];if(!e)return null;e.n--;current=e.k.slice(2);if(cmp(current,start)===0)break;}
  if(ring.length<3)return null;out.push(ring);if(out.length>65536)return null;}
 return out;}
const square=(x,y,n=1)=>[[x,y],[x+n,y],[x+n,y+n],[x,y+n]];
const cases=[[square(0,0),square(1,0)],[square(0,0),square(3,0)],[square(0,0),square(1,0),square(0,0)],[square(-0,0),square(1,0)],[square(-2,-2),square(-1,-2)],[square(0,0),[[0,0],[1,0]]]];
for(let i=0;i<100;i++){const x=i%7-3,y=i%5-2;cases.push([square(x,y),square(x+1,y),square(x,y+1)]);}
for(const c of cases)assert.deepEqual(compute(c,true),compute(c,false));assert.equal(compute(cases[1],true),null);assert.notEqual(compute(cases[0],true),null);assert.equal(compute(cases[5],true),null);
console.log(cases.length,'cases: adjacent, disjoint, duplicate, signed-zero, negative and invalid; flat and sorted-map results agree');
