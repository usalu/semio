const fs = require('fs');
const path = require('path');
const clip = require(path.join(process.cwd(), 'node_modules/polygon-clipping'));
const fixture = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const circle = Array.from({length: 16384}, (_, i) => { const a=2*Math.PI*i/16384; return [fixture.radius*(1+Math.cos(a)),fixture.radius*(1+Math.sin(a))]; });
circle.push(circle[0]);
function area(poly) { return poly.reduce((sum, ring, i) => sum + (i ? -1 : 1)*Math.abs(ring.slice(1).reduce((a,p,j)=>a+ring[j][0]*p[1]-p[0]*ring[j][1],0))/2,0); }
for (const c of fixture.cases) {
 const [x,y,z]=c.translation, [w,h,d]=c.size;
 const rect=[[x,y],[x+w,y],[x+w,y+h],[x,y+h],[x,y]];
 const shape=clip.intersection([circle],[rect]);
 const volume=shape.reduce((a,p)=>a+area(p),0)*Math.max(0,Math.min(fixture.height,z+d)-Math.max(0,z));
 if(Math.abs(volume-c.volume)>1e-7*Math.max(1,c.volume)) throw Error(c.name+': '+volume+' != '+c.volume);
 console.log(c.name,volume);
}
