import { readFileSync } from "node:fs";
const r=JSON.parse(readFileSync(process.argv[2]));
for(const [name,list] of [["box",r.boxes],["undo",r.undo]]) list.forEach((b,i)=>{
  const up=b.log.find(l=>name==="box"?l[1]==="up":l[1]==="key"&&l[2].toLowerCase()==="z");
  console.log(name,i,b.gap??"",up?"up":"noup","objects",JSON.stringify(b.log.filter(l=>["objects","painted"].includes(l[1])).map(l=>[l[1],(l[0]-(up?.[0]??0)).toFixed(0),l[2]])));
});
const b=r.boxes[+process.argv[3]||0];
const t0=b.log.find(l=>l[1]==="up")[0], outs=new Map();
for(const l of [...b.log].sort((a,c)=>a[0]-c[0])){ if(l[0]<t0-5)continue;
  if(l[1]==="out")outs.set(l[3],l);
  else if(l[1]==="in"&&outs.has(l[3])){const o=outs.get(l[3]);console.log((o[0]-t0).toFixed(0).padStart(4),(l[0]-o[0]).toFixed(0).padStart(3),o[4],l[4],l[5]>50?"patch="+(l[5]/1024).toFixed(1)+"K":"",l[6]>300?"eff="+(l[6]/1024).toFixed(1)+"K":"",(l[8]||"").replace(/send-message,?/g,"m"),"|",o[6],l[7]?"=> "+l[7]:"",l[9]?"fx "+l[9]:"");}
  else if(l[1]==="hop"){if(/^refresh|^invoke|^commit/.test(l[2]))console.log((l[0]-t0).toFixed(0).padStart(4),"   == ",l[2],(+l[3]).toFixed(0)+"ms",l[4]);} else if(l[1]!=="in"&&l[1]!=="gpu")console.log((l[0]-t0).toFixed(0).padStart(4),"   --",l.slice(1,5).join(" "));
}
