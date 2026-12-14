// 🪑️ Independently checks four authored chair geometries against IFC witnesses.
import fs from "node:fs";
import path from "node:path";
import {fileURLToPath} from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url)), m=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json")));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,"remaining-ceiling-vectors.json"))).source));
for(const [id,pid,fid] of [["cmp-chair-1",2200,2201],["cmp-chair-2",2211,2212],["cmp-chair-3",2219,2220],["cmp-chair-4",2230,2231]]){
 const component=h.components[id],params={};
 for(const [k,v] of Object.entries(h.family_parameters).sort())if(k.startsWith(component.family+".")&&v.family===component.family)params[v.name]=v.value;
 for(const [k,v] of Object.entries(h.component_overrides).sort())if(k.startsWith(id+".")&&v.component===id)params[v.name]=v.value;
 function expr(text){const numeric=text.replace(/(\d+(?:\.\d+)?)\s*(mm|cm|m)\b/g,(_,n,u)=>String(Number(n)*({m:1,cm:.01,mm:.001}[u]))).replace(/[A-Za-z_][A-Za-z_0-9]*/g,n=>{if(!(n in params))throw Error(n);return "("+expr(params[n])+")"});if(!/^[0-9.()+*/\-\s]+$/.test(numeric))throw Error("unsupported expression");return Function("return ("+numeric+")")()}
 const solids=Object.entries(h.family_solids).filter(([_,v])=>v.family===component.family).sort().map(([key,row])=>{if(row.visible!=="true"||!row.shape.Cuboid)throw Error("unsupported solid");const q=row.shape.Cuboid;return {key,corner:[q.x,q.y,q.z].map(expr),size:[q.width,q.depth,q.height].map(expr),offset:[row.offset.x,row.offset.y,row.offset.z].map(expr)}});
 if(component.host||component.mirrored||solids.length!==6)throw Error("fixture changed");
 const points=[],faces=[],seen=new Map();
 for(const {corner:[x,y,z],size:[w,d,height],offset:[ox,oy,oz]} of solids){const lo=[[x+ox,y+oy,z+oz],[x+w+ox,y+oy,z+oz],[x+w+ox,y+d+oy,z+oz],[x+ox,y+d+oy,z+oz]],hi=lo.map(p=>[p[0],p[1],p[2]+height]),tri=[];for(const a of [[3,0,1],[3,1,2]])tri.push([lo[a[0]],lo[a[2]],lo[a[1]]],[hi[a[0]],hi[a[1]],hi[a[2]]]);for(let a=0;a<4;a++){let n=(a+1)%4;tri.push([lo[a],lo[n],hi[n]],[lo[a],hi[n],hi[a]])}for(const t of tri){let face=[];for(const p of t){const key=p.map(v=>v.toFixed(8)).join(",");if(!seen.has(key)){points.push(p);seen.set(key,points.length)}face.push(seen.get(key))}faces.push(face)}}
 for(const capture of m.captures){const lines=fs.readFileSync(path.join(ticket,capture.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));let pl=line(pid);pl=pl.slice(pl.indexOf("(("));const numbers=Array.from(pl.matchAll(/-?\d+(?:\.\d*)?/g),m=>Number(m[0])),flat=points.flat();if(flat.length!==numbers.length||flat.some((v,i)=>Math.abs(v-numbers[i])>1e-9))throw Error("point mismatch "+id+" "+capture.path);let fl=line(fid);fl=fl.slice(fl.indexOf("((1,2,3)"),fl.lastIndexOf("),$);")+1);const actual=JSON.parse(fl.replaceAll("(","[").replaceAll(")","]"));if(JSON.stringify(actual)!==JSON.stringify(faces))throw Error("face mismatch "+id);console.log(capture.path,id,points.length,"points",faces.length,"faces verified");}
}
