const fs = require('fs');
const path = require('path');
const clip = require(path.join(process.cwd(), 'node_modules/polygon-clipping'));
const files = fs.readdirSync('✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🔢️subset-sum');
const fixture = JSON.parse(fs.readFileSync(path.join('✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial/🔢️subset-sum', files.find(f => f.includes('cylinder-intersection.json')))));
const n=4096;
const circle=Array.from({length:n},(_,i)=>[1+Math.cos(2*Math.PI*i/n),1+Math.sin(2*Math.PI*i/n)]); circle.push(circle[0]);
for (const c of fixture.obliqueCases.filter(c => c.volume !== null)) {
 const [x,y,z]=c.translation, [w,h,d]=c.size, [, , q, r]=c.rotation, norm=q*q+r*r;
 const co=(r*r-q*q)/norm, si=2*q*r/norm;
 const poly=[[0,0],[w,0],[w,h],[0,h],[0,0]].map(([u,v])=>[x+co*u-si*v,y+si*u+co*v]);
 const result=clip.intersection([circle],[poly]);
 const area=result.reduce((a,p)=>a+p.reduce((b,ring,i)=>b+(i ? -1 : 1)*Math.abs(ring.slice(1).reduce((s,v,j)=>s+ring[j][0]*v[1]-v[0]*ring[j][1],0))/2,0),0);
 const v=area*Math.max(0,Math.min(1,z+d)-Math.max(0,z));
 if(Math.abs(v-c.volume)>1e-10) throw Error(`${c.name}: ${v} != ${c.volume}`);
 console.log(c.name, v);
}
