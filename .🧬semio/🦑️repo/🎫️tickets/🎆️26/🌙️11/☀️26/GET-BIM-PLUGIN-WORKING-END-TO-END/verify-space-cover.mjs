// 🏠️ Check the source-derived basement cover against both IFC witnesses.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=path.dirname(fileURLToPath(import.meta.url));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,'remaining-ceiling-vectors.json'))).source));
const captures=JSON.parse(fs.readFileSync(path.join(ticket,'ground-bay-history.vectors.json'))).captures;
const room=h.spaces['sp-b1'], seed=room.boundary.Bounded.seed, own=h.storeys[room.storey];
const upper=Object.entries(h.storeys).filter(([,s])=>s.building===own.building&&s.level>own.level).sort((a,b)=>a[1].level-b[1].level||a[0].localeCompare(b[0]))[0]?.[0];
if(Object.values(h.ceilings).some(c=>c.storey===room.storey))throw Error('hanging ceiling');
function contains(v){let inside=false;for(let i=0;i<v.length;i++){const a=v[i],b=v[(i+1)%v.length],dx=b.point.x-a.point.x,dy=b.point.y-a.point.y;
 if(a.bulge){const k=(1-a.bulge*a.bulge)/(4*a.bulge),cx=(a.point.x+b.point.x)/2-dy*k,cy=(a.point.y+b.point.y)/2+dx*k,r=Math.hypot(a.point.x-cx,a.point.y-cy);if(seed.x>=cx-r-1e-9&&seed.x<=cx+r+1e-9)throw Error('arc intersects ray');}
 if((a.point.x>seed.x)!==(b.point.x>seed.x)){const y=a.point.y+(seed.x-a.point.x)*dy/dx;if(Math.abs(y-seed.y)<1e-9)throw Error('boundary');if(y>seed.y)inside=!inside;}}
 return inside;}
const covering=Object.entries(h.slabs).filter(([,s])=>s.storey===upper&&contains(s.boundary)&&!s.holes.some(contains)).map(([id,s])=>({id,offset:s.offset,depth:(h.slab_types[s.slab_type]?.layers??[]).reduce((n,l)=>n+Math.max(l.thickness,0),0)})).sort((a,b)=>b.depth-a.depth||a.id.localeCompare(b.id));
const clear=covering.length?Math.max(own.height+covering[0].offset-covering[0].depth,0):own.height;
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),'utf8').split('\n');const row=lines.find(s=>s.startsWith('#2332='));const value=Number(row.match(/,([^,()]+)\);$/)?.[1]);if(!Number.isFinite(value)||Math.abs(value-clear)>1e-9)throw Error('height mismatch '+cap.path);console.log(cap.path,'source-derived clear height',clear,'matches #2332');}
