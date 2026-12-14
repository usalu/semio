// 🏠️ Check the split basement rectangle independently from authored wall axes and both IFC witnesses.
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const ticket=path.dirname(fileURLToPath(import.meta.url));
const h=JSON.parse(fs.readFileSync(JSON.parse(fs.readFileSync(path.join(ticket,'remaining-ceiling-vectors.json'))).source));
const captures=JSON.parse(fs.readFileSync(path.join(ticket,'ground-bay-history.vectors.json'))).captures;
const room=h.spaces['sp-b1'],seed=room.boundary.Bounded.seed, walls=Object.values(h.walls).filter(w=>w.storey===room.storey);
if(Object.values(h.curtain_walls).some(c=>c.storey===room.storey))throw Error('curtain');
let x0=-Infinity,x1=Infinity,y0=-Infinity,y1=Infinity;
for(const w of walls){if(w.location!=='Center')throw Error('wall location');const t=h.wall_types[w.wall_type].layers.reduce((v,l)=>v+Math.max(l.thickness,0),0)/2;const a=w.axis.Line?.start,b=w.axis.Line?.end;
 if(!a){const arc=w.axis.Arc;if(!arc)throw Error('axis');const p=arc.start,q=arc.end,k=(1-arc.bulge**2)/(4*arc.bulge),cx=(p.x+q.x)/2-(q.y-p.y)*k,cy=(p.y+q.y)/2+(q.x-p.x)*k,r=Math.hypot(p.x-cx,p.y-cy);if(cx-r-t<=seed.x)throw Error('curve overlaps seed ray');continue;}
 if(a.x===b.x&&Math.min(a.y,b.y)<seed.y&&seed.y<Math.max(a.y,b.y)){if(a.x+t<seed.x)x0=Math.max(x0,a.x+t);if(a.x-t>seed.x)x1=Math.min(x1,a.x-t);}
 if(a.y===b.y&&Math.min(a.x,b.x)<seed.x&&seed.x<Math.max(a.x,b.x)){if(a.y+t<seed.y)y0=Math.max(y0,a.y+t);if(a.y-t>seed.y)y1=Math.min(y1,a.y-t);}}
const ring=[[x0,y0],[x1,y0],[x1,y1],[x0,y1]];if(!ring.flat().every(Number.isFinite))throw Error('missing barrier');
for(const cap of captures){const lines=fs.readFileSync(path.join(ticket,cap.path),'utf8').split('\n'),line=id=>lines.find(x=>x.startsWith('#'+id+'='));const ids=Array.from(line(2330).matchAll(/#(\d+)/g),m=>Number(m[1])).slice(1);if(ids.length!==5||ids[0]!==ids[4])throw Error('loop');
 for(let i=0;i<4;i++){const row=line(ids[i]),v=Array.from(row.slice(row.indexOf('((')).matchAll(/-?\d+(?:\.\d*)?/g),m=>Number(m[0]));if(v.length!==2||v.some((x,j)=>Math.abs(x-ring[i][j])>1e-9))throw Error('point '+i+' '+cap.path);}console.log(cap.path,'authored axis rectangle matches #2330');}
