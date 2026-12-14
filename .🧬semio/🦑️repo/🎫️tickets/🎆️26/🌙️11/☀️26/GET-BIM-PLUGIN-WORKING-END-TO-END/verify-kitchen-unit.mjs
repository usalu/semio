// 🛏️ Independently checks the authored Kitchen Unit against two IFC witnesses.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const ticket=path.dirname(fileURLToPath(import.meta.url));
const m=JSON.parse(fs.readFileSync(path.join(ticket,"ground-bay-history.vectors.json")));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,"remaining-ceiling-vectors.json"))).source));
const id="cmp-kitchen-unit", component=h.components[id], params={};
for(const [k,v] of Object.entries(h.family_parameters).sort()) if(k.startsWith(component.family+".")&&v.family===component.family) params[v.name]=v.value;
for(const [k,v] of Object.entries(h.component_overrides).sort()) if(k.startsWith(id+".")&&v.component===id) params[v.name]=v.value;
function expr(text) {
  const numeric=text.replace(/(\d+(?:\.\d+)?)\s*(mm|cm|m)\b/g,(_,n,u)=>String(Number(n)*({m:1,cm:.01,mm:.001}[u])))
    .replace(/[A-Za-z_][A-Za-z_0-9]*/g,n=>{if(!(n in params))throw Error(n);return "("+expr(params[n])+")"});
  if(!/^[0-9.()+*/\-\s]+$/.test(numeric)) throw Error("unsupported fixture expression");
  return Function("return ("+numeric+")")();
}
const solids=Object.entries(h.family_solids).filter(([_,v])=>v.family===component.family).sort().map(([key,row])=>{
  if(row.visible!=="true"||!row.shape.Cuboid)throw Error("unsupported fixture solid");
  const q=row.shape.Cuboid;
  return {key,corner:[q.x,q.y,q.z].map(expr),size:[q.width,q.depth,q.height].map(expr),offset:[row.offset.x,row.offset.y,row.offset.z].map(expr)};
});
if(solids.length!==2||Object.values(component).includes(true)) throw Error("fixture shape changed");
const points=[],faces=[],seen=new Map();
for(const {corner:[x,y,z],size:[w,d,height],offset:[ox,oy,oz]} of solids){
 const lo=[[x+ox,y+oy,z+oz],[x+w+ox,y+oy,z+oz],[x+w+ox,y+d+oy,z+oz],[x+ox,y+d+oy,z+oz]];
 const hi=lo.map(p=>[p[0],p[1],p[2]+height]),tri=[];
 for(const a of [[3,0,1],[3,1,2]])tri.push([lo[a[0]],lo[a[2]],lo[a[1]]],[hi[a[0]],hi[a[1]],hi[a[2]]]);
 for(let a=0;a<4;a++){let n=(a+1)%4;tri.push([lo[a],lo[n],hi[n]],[lo[a],hi[n],hi[a]])}
 for(const t of tri){let face=[];for(const p of t){const key=p.map(v=>v.toFixed(8)).join(",");if(!seen.has(key)){points.push(p);seen.set(key,points.length)}face.push(seen.get(key))}faces.push(face)}
}
const wall=h.walls[component.host],axis=wall.axis.Line,dx=axis.end.x-axis.start.x,dy=axis.end.y-axis.start.y,length=Math.hypot(dx,dy),tx=dx/length,ty=dy/length;
const rx=component.position.x-axis.start.x,ry=component.position.y-axis.start.y,t=Math.max(0,Math.min(length,rx*tx+ry*ty)),side=tx*ry-ty*rx>=0?1:-1,nx=-ty*side,ny=tx*side;
const depth=h.wall_types[wall.wall_type].layers.reduce((a,b)=>a+b.thickness,0)/2,position=[axis.start.x+tx*t+nx*depth,axis.start.y+ty*t+ny*depth,component.elevation],yaw=Math.atan2(-nx,ny)+component.rotation;
if(Math.abs(Math.abs(yaw)-Math.PI)>1e-12||position.some((v,i)=>Math.abs(v-[7.6,7.815,0][i])>1e-12)) throw Error("placement mismatch");
for(const capture of m.captures){
 const lines=fs.readFileSync(path.join(ticket,capture.path),"utf8").split("\n"),line=id=>lines.find(x=>x.startsWith("#"+id+"="));
 const nums=(s)=>Array.from(s.matchAll(/-?\d+(?:\.\d*)?/g),m=>Number(m[0]));
 let pl=line(2243);pl=pl.slice(pl.indexOf("(("));const numbers=nums(pl),flat=points.flat();
 if(flat.length!==numbers.length||flat.some((v,i)=>Math.abs(v-numbers[i])>1e-9)) throw Error("point mismatch "+capture.path);
 let fl=line(2244);fl=fl.slice(fl.indexOf("((1,2,3)"),fl.lastIndexOf("),$);")+1);const actual=JSON.parse(fl.replaceAll("(","[").replaceAll(")","]"));
 if(JSON.stringify(actual)!==JSON.stringify(faces)) throw Error("face mismatch "+capture.path);
 for(const [id,prefix] of [[2245,"#2245=IFCSHAPEREPRESENTATION(#5,"],[2246,"#2246=IFCPRODUCTDEFINITIONSHAPE($,$,(#2245));"],[2247,"#2247=IFCCARTESIANPOINT((7.6,7.815,0.));"],[2248,"#2248=IFCAXIS2PLACEMENT3D(#2247,#522,#936);"],[2249,"#2249=IFCLOCALPLACEMENT(#488,#2248);"],[2250,"#2250=IFCBUILDINGELEMENTPROXY("]])if(!line(id)?.startsWith(prefix))throw Error("IFC row mismatch "+id);
 console.log(capture.path,solids.length+" solids, "+points.length+" points, "+faces.length+" faces, placement and IFC rows verified");
}
