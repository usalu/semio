import { readFileSync } from "node:fs";
const r=JSON.parse(readFileSync(process.argv[2]));
const med=a=>{a=[...a].sort((x,y)=>x-y);return a.length?a[Math.floor(a.length/2)]:0;};
const stats=(entries,start)=>{
  const log=entries.log, t0=log.find(start)?.[0]; if(t0===undefined) return null;
  const painted=log.find(l=>l[1]==="painted"&&l[0]>t0)?.[0], obj=log.find(l=>l[1]==="objects"&&l[0]>t0)?.[0];
  if(!painted)return null;
  const outs=new Map(),turns=[];
  for(const l of log){if(l[1]==="out")outs.set(l[3],l);if(l[1]==="in"&&outs.has(l[3])){const o=outs.get(l[3]);turns.push({a:o[0],b:l[0],kind:o[4],up:o[5],patch:l[5],eff:l[6],effects:l[8],patchWords:l[7],what:o[6],status:l[4]});}}
  const window=turns.filter(x=>x.b>t0&&x.a<painted);
  const guest=window.reduce((s,x)=>s+Math.min(x.b,painted)-Math.max(x.a,t0),0);
  const sum=(k,i,j)=>log.filter(l=>l[1]===k&&l[0]>=t0&&l[0]<=painted).reduce((s,l)=>s+l[j],0);
  return {total:painted-t0,toDom:obj-t0,turns:window.length,guest,patchKB:window.reduce((s,x)=>s+x.patch,0)/1024,effKB:window.reduce((s,x)=>s+x.eff,0)/1024,
    parse:sum("parse",2,3),parseKB:sum("parse",2,2)/1024,stringify:sum("stringify",2,3),gpu:sum("gpu",2,3),gpuKB:sum("gpu",2,2)/1024,long:log.filter(l=>l[1]==="long"&&l[0]+l[2]>t0&&l[0]<painted).reduce((s,l)=>s+l[2],0),
    firstTurn:window.length?Math.max(0,window[0].a-t0):0,list:window.map(x=>`${(x.a-t0).toFixed(0)}+${(x.b-x.a).toFixed(0)} ${x.kind} ${x.status} patch=${(x.patch/1024).toFixed(1)}K eff=${(x.eff/1024).toFixed(1)}K ${x.effects}`)};
};
const show=(name,rows)=>{rows=rows.filter(Boolean);if(!rows.length){console.log(name,"none");return;}const o={};for(const k of Object.keys(rows[0]))if(k!=="list")o[k]=Math.round(med(rows.map(r=>r[k])));console.log(name,rows.length,JSON.stringify(o));};
const up=b=>b[1]==="up", key=b=>b[1]==="key"&&b[2].toLowerCase()==="z";
console.log("objects",r.objects);
for(const gap of [600,20]) show("box gap "+gap,r.boxes.filter(b=>b.gap===gap).map(b=>stats(b,up)));
show("undo",r.undo.map(b=>stats(b,key)));show("redo",r.redo.map(b=>stats(b,key)));
if(process.argv[3]){const s=stats(r.boxes[Number(process.argv[3])],up);console.log(s.list.join("\n"));}
