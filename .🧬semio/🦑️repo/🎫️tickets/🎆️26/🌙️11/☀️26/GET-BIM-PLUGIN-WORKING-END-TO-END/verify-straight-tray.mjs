// 🌀️ Check authored tray sweep and warm-order weld against both IFC witnesses.
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,"remaining-ceiling-vectors.json"))).source));
const captures=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json"))).captures;
const row=h.mep_elements["mep-tray-living"], [a,b]=row.path, {width,height}=row.shape.Tray;
if(row.path.length!==2||a.z!==b.z||!width||!height)throw Error("unsupported tray");
const dx=b.x-a.x,dy=b.y-a.y,len=Math.hypot(dx,dy),r=[dy/len,-dx/len,0],section=[[-width/2,-height/2],[width/2,-height/2],[width/2,height/2],[-width/2,height/2]];
const rings=[a,b].map(p=>section.map(([x,z])=>[p.x+r[0]*x,p.y+r[1]*x,p.z+z]));
let triangles=[];
for(let j=0;j<4;j++){let k=(j+1)%4;triangles.push([rings[0][j],rings[0][k],rings[1][k]],[rings[0][j],rings[1][k],rings[1][j]])}
for(let j=1;j<3;j++)triangles.push([rings[0][0],rings[0][j+1],rings[0][j]],[rings[1][0],rings[1][j],rings[1][j+1]]);
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const vol=triangles.reduce((s,[a,b,c])=>s+dot(a,cross(b,c))/6,0);
if(vol<0)triangles=triangles.map(([a,b,c])=>[a,c,b]);
const points=[],faces=[],seen=new Map();
for(const tri of triangles){let f=[];for(const p of tri){let key=p.map(v=>v.toFixed(8)).join(",");if(!seen.has(key)){points.push(p);seen.set(key,points.length)}f.push(seen.get(key))}faces.push(f)}
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));let pl=line(2308);pl=pl.slice(pl.indexOf("(("));let numbers=Array.from(pl.matchAll(/-?\d+(?:\.\d*)?/g),m=>Number(m[0])),flat=points.flat();if(flat.length!==numbers.length||flat.some((v,i)=>Math.abs(v-numbers[i])>1e-9))throw Error("point mismatch "+cap.path);let fl=line(2309);fl=fl.slice(fl.indexOf("((1,2,3)"),fl.lastIndexOf("),$);")+1);let actual=JSON.parse(fl.replaceAll("(","[").replaceAll(")","]"));if(JSON.stringify(actual)!==JSON.stringify(faces))throw Error("faces "+cap.path);console.log(cap.path,points.length,"ordered points",faces.length,"faces verified");}
